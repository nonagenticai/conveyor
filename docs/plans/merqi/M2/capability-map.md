---
document: merqi/M2-capability-map
version: 1
status: draft
project: M2
category: architecture-design
owner: solution-architect
reviewer: programme-architect
review_date: 2027-01-15
---

# M2 — the capability map and the coverage partition

## 1. Method and authority

The map partitions every row of the measured current state into exactly one owner and one
conveyor destination. The source of record is
`docs/plans/merqi/M1/procedure-inventory.md` (merged by #2081):

| Source set | Rows | M1 table |
|---|---|---|
| project types | 17 | §1 (16 w2v types plus the conveyor-only `audit_video`) |
| stage/step definitions | 140 | §2 |
| authoring presets | 5 | §3 |
| prompt templates | 21 | §4 |
| **total** | **183** | |

The partition rules:

1. **Family owner.** A project type belongs to exactly one family: **video**, **audit**,
   **design** or **app_review**. A stage row inherits the family of the project type it is
   declared in. The authoring rows belong to the fabric-procedures unit.
2. **Destination kind.** Every row names exactly one conveyor home: a **blueprint phase** (the
   committed blueprint data binds a registered action) or a **procedure/knowledge row** (the M2
   storage design in `procedure-conversion-design.md`), with the action it calls where one is
   cited.
3. **No second owner.** A row that appears in two families is a defect; the check refuses it.
4. **Deployment boundary.** A destination that needs a live external service is recorded with its
   blocked state (`video_gen` has no platform service; the live leg is BYO with evidence).

The instrument is `scripts/ci/check-m2-coverage.py` (no network, no database): it parses the M1
tables, applies the family map and asserts the destination kind and the measured counts. Exit 0 is
the row-level proof of this map; the map below is its readable form.

## 2. The family partition (measured)

| Family | Project types | Type rows | Stage rows | Total | Family proof (backlog) |
|---|---|---|---|---|---|
| video | `action_reel`, `audiobook`, `course`, `demo_video`, `generic`, `lesson`, `promo`, `showcase` | 8 | 100 | 108 | #2118 — video family: eight project types prove record → edit → publish end to end |
| audit | `cro_audit`, `growth_bundle`, `marketing_scorecard`, `seo_audit`, `website_review`, `audit_video` (conveyor-only) | 6 | 29 | 35 | #2119 — audit family: five project types prove capture → assess → report end to end |
| design | `web_design`, `web_design_v2` | 2 | 5 | 7 | #2120 — design family: web_design and web_design_v2 prove redesign → document end to end |
| app_review | `app_review` | 1 | 6 | 7 | #2121 — app_review: the mobile-app review proves capture → assess → report on #1992's flow |
| **total** | | **17** | **140** | **157** | |

Every one of the 16 w2v types appears once; `audit_video` is the conveyor-only addition recorded
by M1. The 26 authoring rows (5 presets + 21 prompt templates) are a fifth set, owned by the
fabric-procedures unit, and are not a project type.

## 3. Destinations

### 3.1 Blueprint phases

The committed blueprint data (`crates/produce/blueprints/`, the manifest type in
`crates/produce/src/manifest.rs:BLUEPRINT_JSON`) holds 16 blueprints and 79 phases binding 28
distinct actions; `unresolved.json` is measured `[]`. The M2 baseline measured 70/27; #1976 added
the three animation phases and `decks.animate`, and #2111 adds the six slide stages (five `slides`
phases plus the website-review `slide_plan`) without a new action name. A stage row whose M1
conversion target names a blueprint phase is carried by that phase (e.g. `demo_video/screen_capture`
→ `media.record_browser`).

### 3.2 Procedures and knowledge rows

A stage row whose M1 target says "procedure row (M2 storage)" or "procedure/knowledge row" is not
a blueprint phase. Its home is a database-resident procedure or knowledge row, designed in
`procedure-conversion-design.md` and built by the fabric-procedures unit. This is the largest
destination class: the direction, selection, reconciliation, evaluation and manifest stages that
are not a single action call.

The six predecessor microservices convert as processes/procedures, not as services:

| Predecessor | Function | Conveyor destination |
|---|---|---|
| analyzer | site/video/app/content analysis | `analyse.*` actions + procedure rows |
| brand | brand and ICP extraction | `analyse.brand` + procedure rows |
| critique | scored assessment | `analyse.assess` + procedure rows |
| review | review queue and findings | `review.*`, `produce.qc` + procedure rows |
| narrative | storyline and narration text | `produce.script`, `produce.storyboard` + procedure rows |
| script | script generation and repair | `produce.script` + procedure rows |

### 3.3 Authoring rows

The 5 presets (default, launch_film_punchy, explainer_calm, demo_forward, founder_story) and the
21 prompt templates (17 script templates, 2 storyline templates, 1 analysis, 1 editing) become
knowledge rows. A template in a repository file is out of contract (D2); the knowledge row is the
destination, and the fabric-procedures unit owns their conversion.

## 4. Present state and the gap

| Destination class | State at `main@2d21f4d61a` | Owning unit (backlog) |
|---|---|---|
| `analyse.*` actions (9) and media measurement | registered | #2107 |
| `media.*` executor kinds (19) | registered; 21 compile refusals + the produce refusals remain | #2108; #2109; #2110 |
| `produce.*` (9), `decks.*` (1) | registered | #2114; #2111 |
| `youtube.*` (10) | registered; the live leg is credential-gated | #2116 |
| `webscraper.*` (2) | registered; `scrape_url` is bound by no blueprint phase | #2107 (the research inputs the scan stages call) |
| `storyboards.*`, `annotations.*`, `review.*` | registered; the branch screen is #2064 P7 | #2112 |
| procedures/knowledge rows | **absent as rows**; the M1 targets are the design input | #2105 |
| run/scheduling over procedures | partially present (`runs.*`); the lifecycle mapping is designed in `orchestration-design.md` | #2117 |
| BYO GPU connections | 6 registrable; `vlm`/`ocr` absent; video has no platform service | #2106 |
| artifact review surface (fabric-wide) | existing inbox/annotations/documents measured by `client-surface-map.md` | #2122 |
| M5V studio (video editing) | W1–W2 and W5 on the lane; W3–W8 open | #1749 (existing) |

## 5. The check

```bash
python3 -I scripts/ci/check-m2-coverage.py
# rows: 17 project types + 140 stages + 5 presets + 21 templates = 183
# family counts: app_review=7, audit=35, design=7, video=108
# PASS: every row has exactly one family owner and one destination kind
```

A row added to the M1 inventory without a family or destination reds the check; the fix is the
map, never a silent omission.
