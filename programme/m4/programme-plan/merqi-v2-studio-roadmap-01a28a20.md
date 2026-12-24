---
document_id: "01a28a20-d6ab-71bf-922b-80320ec9c2f1"
version: 1
title: "merqi v2 — studio roadmap"
project: "M4"
unit: "M4"
category: "programme-plan"
published_at: "2026-12-18T17:10:48.580221+00:00"
---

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
This lane (#2779) adds the **M8** project row, so the seed becomes **71 projects**; after
`programmes.refresh` the live tenant lists the 14 seed-only rows plus M8 (15 rows) with their
boards. The 14 seed-only rows are `A1, ASSET, C1, M1, M3, M4, M5A, M5B, M5C, M5T, M5V, M6, M7, W1` — the
#2450-registered merqi rows are not installed in the live tenant yet, so the studio Projects page
cannot show them until `programmes.refresh` runs and the pack data is refreshed (ruling 25 / issue
#2779 P4). The motion below is the merqi.nl ten-stage pull motion; **Lead qualification +
handover** is carried as its own row (ruling 26).

| merqi.nl motion stage | conveyor home (measured actions) | state 2026-12-15 | owning row |
|---|---|---|---|
| **Strategy** — positioning, ICP, personas, claims, messaging; evidence-backed, claims approved | **none** (G8 gate) | **absent — first new build (M8, next unit)** | **M8 (new project row)** |
| **Brand** — name, voice, visuals, narrative (Perceived Value Index candidate identity) | `analyse.brand` (#2435 OPEN), `analyse.assess`, `webdesign.*` | partial — brand identity documents are in M8's first delivery (ruling 32) | **M8** + M5B |
| **Prospecting** — ICP → ranked evidenced accounts; discovery only | `webscraper.*`, `research.*`, `analyse.*`; M4 campaign programmes (#2454 merged) | partial | M4 + M5B |
| **Reconnaissance** — dossier from public signals; robots.txt; no scraping/bought lists | `research.*` (`web_capture`, `media_search`/transcript, `papers_search`, `repo_read`/snapshot, `book_query`), `webscraper.*`, `analyse.site`/`analyse.content` | partial | M5B |
| **Creative & content plan** — text, stills, audio; editorial/placement plan; policy-checked | `produce.*` (brief, script, storyboard, still, qc, render, run, blueprints, deliver, deck), `decks.*`, `media.*` (20), `storyboards.*`, `narration.*`, `music.*`, `captions.*`, `blog.*` (33) | built / in flight: M5T #1725 CLOSED, M5V #1749 CLOSED; flow units #2477–#2484 (PRs #2760, #2763); blog phase 4 #2574 claimed | M5A, BLOG-PROGRAMME, M5T/M5V |
| **Placement** — adapt to surface, time to cadence, place where they pay attention | `site.plan`/`site.publish`/`site.verify` (main's #2383/#2577 family, adopted by #2377 at `2104926af8`), `blog.publish` pipeline, `youtube.*` (credential-gated), `channels.*` | converging; the `site.*` collision was resolved on the lane | W1, BLOG-PROGRAMME |
| **Demand generation** — owned content, newsletter, lead magnets, nurture, landing pages; consent, caps, unsubscribe | `site.plan`/`site.publish` (landing), `lead.capture`, `email.send` + `email_suppression`, `conversations.*` (#2572 merged) | capture + email on the #2377 branch; landing pages via W1; newsletter/nurture procedures absent | W1, M4, BLOG-PROGRAMME |
| **Lead qualification + handover** (ruling 26) | `lead.capture` card + scoring procedure + handover record | absent — V1 build | M4 |
| **Conversational SDR** | agent site channel/webchat (agent #128/#131/#132 merged — website actions, conversation export, CSP-safe widget), `conversations.*` (#2572 merged) | **deferred (ruling 26)** | — (deferred) |
| **Sales** — discovery→close, proposals, pricing, contracts | M3 lead cards (#2453 merged); #2719 sales surfaces ready | **deferred (ruling 26)** | M3 (seed row, deferred) |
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
- **Wave M8 — Strategy capability + studio roadmap (this lane, NEXT):** issue **#2779** — the
  combined lane (ruling 34): this roadmap document and the published roadmap output, the extended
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
- **Wave E — Deferred (later):** conversational SDR, the sales pipeline (**M3**),
  proposals/pricing/contracts, client-tenant (B/C) campaigns, the remaining seven locales,
  `merqi-site` retirement (U7), w2v retirement (**M7**), the GTM engine (U8), and the book
  product's own separate plan and GTM (ruling 29).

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
| D2 | One article through the blog pipeline (research → authoring → review → publish PR → merge-SHA verification). |
| D3 | One asset produced through `produce.*`/`decks.*` (deck or still or audio) and policy-checked. |
| D4 | One lead captured (`lead.capture`), scored/qualified, with a **handover record** to a manual sales process (ruling 26) and consent/suppression enforced. |
| D5 | One diagnostics measurement (`analyse.*`) tied to the campaign, closing publish → proof. |
| D6 | Every step an `action_invocation` row visible in the console audit. |

## Standing queue (measured 2026-12-15)

The live join of issues to rows is the studio Boards tab; this table is the dated record the plan
was baselined on. Never claim an item without re-measuring its state first.

| Owning row | Open issues / PRs | measured state 2026-12-15 | link |
|---|---|---|---|
| W1 | #2652; PR #2707 | PR #2707 (`issue/2652-w1-web-presence` @ `4b3a500c42`, +2728/-584) is BLOCKED; closes #2652 | [web presence plan](../web-presence.md) |
| BLOG-PROGRAMME | #2574 claimed; #2573 rollup; #2716 claimed | phases 1–3 delivered; phase 4 (article pipeline), branch `issue/2574-blog-article-pipeline`, in flight | [blog programme index](../blog/00-INDEX.md) |
| M4 | #2454; #2719 `status:ready` T1 | #2454 (campaign programmes, content governance, measurement) MERGED; #2719 (campaign/lead, sales and contract-metadata acceptance surfaces) ready | [M4 marketing capability brief](M0/briefs/M4-marketing-capability.md) |
| M3 | #2453 | #2453 (lead cards, tenant isolation, procedure run) MERGED; row marked deferred (ruling 26) | [M3 sales brief](M0/briefs/M3-sales-capability.md) |
| M5A | #2433, #2435, #2436, #2438, #2439, #2711, #2738–#2748, #2117, #2118 | units open | [M5A content creation brief](M0/briefs/M5A-content-creation.md) |
| M5B | #2435, #2436, #2119, #2121 | units open; `analyse.brand` (#2435) is M8's brand input | [M5B content analysis brief](M0/briefs/M5B-content-analysis.md) |
| M5C | #2409, #2120 | units open | [M5C website review brief](M0/briefs/M5C-website-review-redesign.md) |
| M5T | #1725 CLOSED; #2477–#2484 (PRs #2760, #2763 open), #2492, #2441, #2648; #2435 | tool estate delivered; flow units #2477–#2484, spec v2 #2492, vlm/ocr #2484, GPU registrations #2441 and image_gen licence #2648 open | [M5T content tool estate brief](M0/briefs/M5T-content-tool-estate.md) |
| M5V | #1749 CLOSED; #2418 | video editing studio delivered; remaining units in flight | [M5V video editing studio brief](M0/briefs/M5V-video-editing-studio.md) |
| M6 | #2455 | seed row, status paused; autonomy substrate and console delivered on #2377/PR #2460 | [M6 growth and Twenty brief](M0/briefs/M6-growth-and-twenty.md) |
| M7 | #2456 | seed row, status draft; w2v retirement after the content projects | [M7 cutover and decommission brief](M0/briefs/M7-cutover-decommission.md) |
| C1 | #2458 | measurement and improvement unit open | [C1 measurement plan](../maturity/C1-measurement-and-improvement.md) |
| M8 | #2779 | this combined lane — roadmap + M8 plan/row + strategy + brand capability (rulings 33–36) | [M8 strategy capability](M8/strategy-capability.md) |

## Tranches

- **Tranche 15 — strategy and studio roadmap:** the M8 strategy + brand capability and the merqi v2
  studio roadmap, with the existing project rows extended (M4, W1, BLOG-PROGRAMME, M5A–M5C, M5T,
  M5V, M6, M7, C1), the new M8 row, the published roadmap output (this document) and the wave
  milestones. The strategy capability's first delivery is the strategy + brand set for conveyor
  (tenant A), then commonpractice.
- **Following tranche — Wave D pull demand generation:** the first pull campaign end to end
  (page, article, asset, lead capture + qualification handover, diagnostics); sales stays deferred
  (ruling 26). The book product is a separate platform and GTM (ruling 29).

## Projects and sequencing

| Project row | Part in the roadmap | Wave | Sequenced after |
|---|---|---|---|
| M6 | autonomy substrate, console, halt and derived modes | A | — |
| W1 | `site.*` governed publish seam and conveyor's own pages | A, B | — |
| M4 | `lead.capture`, `email.send`, campaigns, qualification and handover | A, D | M6, W1 |
| M8 | strategy + brand set: positioning, ICP, personas, claims, messaging, brand identity | M8 | #2377 substrate |
| BLOG-PROGRAMME | article pipeline and first article | B, D | W1 |
| M5A, M5B, M5C | content creation, analysis (`analyse.brand` input to M8) and website review | B, D | — |
| M5T, M5V | content tool estate and video editing studio (w2v flows) | B, D | — |
| C1 | diagnostics and measurement closing publish → proof | D | M4, W1 |
| M7 | w2v retirement after the content projects | E | M5T, M5V |
| M3 | sales pipeline — seed row marked deferred (ruling 26) | E | — |
| A1, ASSET, M1 | supporting seed rows installed by `programmes.refresh` | — | — |

There is no umbrella `MERQI-V2` row (rulings 25 and 33); the roadmap lives on these rows.

## Gates

- **Every unit's gate:** one issue, one branch, one PR with a declared Definition of Ready and
  Definition of Done; the diff-scoped local gate is `scripts/ci/gate-affected.sh`, and the PR's CI
  is the final gate.
- **Strategy gates:** every claim is refused without an active, published tenant source document;
  a person approves every claim (`strategy.claim.approve`, target `strategy_claim/<id>`) and the
  brand identity (`strategy.brand_identity.approve`, target `strategy_brand_identity/<id>`); an
  unapproved claim or identity cannot be used (`409 claim_unapproved`) or published.
- **Output gate:** a public output enters the public window only on a completed approving
  decision for its `documents.publish` gate (`document/<id>`) and, for a strategy document, only
  after every claim and the identity are approved.
- **Wave D closes the loop:** each Wave D acceptance row (D1–D6) is the gate that proves merqi v2
  is usable for strategy and marketing.

## First three months

- **Weeks 1–2:** land Wave A (#2377 on PR #2460) — capability domains, autonomy dial and console,
  three-tenant provisioning, `site.*`, `lead.capture` and `email.send`.
- **Weeks 2–4:** land Wave M8 — this studio roadmap on the extended rows, the M8 row, the
  strategy + brand set for conveyor (tenant A) with person-approved claims and brand identity.
- **Months 2–3:** Wave B content and web publishing for conveyor's own GTM (W1, blog pipeline,
  content tools) and begin Wave D pull demand generation with D1–D6 as its acceptance rows.

## Links

- [merqi programme index](docs/plans/merqi/00-INDEX.md)
- [M0 project dossier](docs/plans/merqi/M0/projects-dossier.md)
- [M8 strategy capability](docs/plans/merqi/M8/strategy-capability.md)
- [owner vision coverage](docs/plans/merqi/M0/owner-vision-coverage.md)
