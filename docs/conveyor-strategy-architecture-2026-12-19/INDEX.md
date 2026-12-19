# Conveyor strategy, motivation & business architecture — document package (2026-12-19)

**Status:** decisions complete; **owner sign-off pending**. Final adversarial review verdict: **SIGN-OFF WITH CONDITIONS** — all must-fix/should-fix items applied in the docs (`00-decisions/04-consistency-audit.md` §9). No repo code, branch, PR or unit issue was created from this work; the single GitHub rollup issue is the intake for these files.

**GitHub rollup issue:** https://github.com/nonagenticai/conveyor/issues/3100 (#3100)

## How to use this folder

1. Read `00-decisions/` in order (principle → capability → data architecture → audit → final reviews).
2. Sign off the owner decisions using the ordered checklist in `00-decisions/06-final-review-readiness.md` §3 (17 deduped decisions; also listed in each decision doc's §owner-decisions and audit §7).
3. Upload **all files in this folder** (the drag-and-drop set: `INDEX.md`, `ALL-DOCUMENTS.md`, `00-decisions/`, `01-prior/`, `02-inputs/`, `03-sources/`, `04-originals/`) to the GitHub rollup issue. `ALL-DOCUMENTS.md` is a single-file concatenation if the issue UI prefers one attachment.
4. A future session splits the rollup into the canonical delivery units (below) as full issue-contract bodies and passes `python3 scripts/ci/board.py --contract-body <body>` / `--dor` before creating unit issues.

## Manifest (bytes · sha256 · role)

| File | Role | Bytes | sha256 (first 16) |
|---|---|---|---|
| `00-decisions/01-principles-authoritative.md` | Decision — PF-1 v5 authoritative principle catalogue AP-01…AP-20 (with fixes applied) | 46320 | `f5e842a1243159cc…` |
| `00-decisions/02-capability-catalogue-decision.md` | Decision — capability catalogue C-01…C-22 (22 defined / 21 active), 7 L1 default domains, facilitation maps A/B (with fixes applied) | 68634 | `d77953442e0f22af…` |
| `00-decisions/03-data-architecture-evolution.md` | Decision — data architecture as-is→to-be; migrations 0226/0227/0228, code-only changes, seeds, contents, units DU1–DU6 (with fixes applied) | 72791 | `49b1e8aa5db01ad6…` |
| `00-decisions/04-consistency-audit.md` | Audit + fix logs: consistency audit, §8 audit fixes, §9 final-review fixes (MF/SF/NT) | 34618 | `8a0b30da34cbd291…` |
| `00-decisions/05-final-review-adversarial.md` | Final adversarial review before sign-off — SIGN-OFF WITH CONDITIONS (MF-1…MF-5, SF-1…SF-8) | 18743 | `2155474a7e15eb4b…` |
| `00-decisions/06-final-review-readiness.md` | Final readiness review — 26 proposals → canonical unit set, waves, template gaps, owner decisions | 20786 | `26341b9c0ecee8c6…` |
| `01-prior/01-strategy-motivation-report-plan.md` | Prior report + plan (corrected ArchiMate model, disjointment, capability design, CU0–CU8) — superseded where later decisions differ | 51250 | `d6b3e2839a6a4723…` |
| `01-prior/02-strategy-motivation-analysis.md` | Analysis A — Motivation/Strategy inventory, legal trace chains, gaps G-01…G-12, disjointment diagnosis | 66431 | `a0052c59459e92df…` |
| `01-prior/03-app-capability-analysis.md` | Analysis B — product capability design (options, join design, CU1–CU7 BDD skeletons, risks) | 56611 | `80cdbf6415703733…` |
| `02-inputs/01-argument-spec-invariants.md` | Advocate — case for SPEC §3 P1–P11 as authoritative | 17722 | `39fc7860e2dc318c…` |
| `02-inputs/02-argument-pf1-architecture-principles.md` | Advocate — case for PF-1 P1–P10 as authoritative | 30331 | `8c364212e2b97565…` |
| `03-sources/01-deck-togaf-adm-non-agentic.md` | Source transcript — TOGAF ADM - Non-Agentic deck (59/59 slides) | 32884 | `78d98ffdd240c4d0…` |
| `03-sources/02-deck-adm-applied-architecture-capability.md` | Source transcript — ADM Applied on Architecture Capability deck (59/59 slides) | 33318 | `bb8b86c71a08f1b8…` |
| `03-sources/03-articles-digest.md` | Source digest — 8 URLs (7 readable; Horizzon help page JS-only unreadable) | 52886 | `24e4351b356d776f…` |
| `03-sources/04-gemini-model-ideas.md` | Source — Gemini-drafted Motivation/Strategy Mermaid models + mapping table (stimulus under critique) | 9755 | `8f4e2c2946756fc2…` |
| `03-sources/05-repo-evidence.md` | Source — read-only repo survey (SPEC/plans/capability/machinery evidence) | 24761 | `bd1add20654f00f5…` |
| `ALL-DOCUMENTS.md` | Concatenation of all 16 markdown documents in reading order (for single-file upload) | 639210 | `b0c4ba18d5633573…` |
| `04-originals/TOGAF-ADM-Non-Agentic-English-Reviewed.pptx` | Original source deck (copy; original also in ~/Downloads) | 556744 | `36da8e54fe89bb03…` |
| `04-originals/ADM-Applied-on-Architecture-Capability.pptx` | Original source deck (copy; original also in ~/Downloads) | 1740302 | `814ad16437b23e22…` |

Full sha256 list:
- `/Users/georgedekker/Movies/nonagenticai/conveyor/docs/conveyor-strategy-architecture-2026-12-19/00-decisions/01-principles-authoritative.md`
  - sha256 `f5e842a1243159cc0a694edc89198f3133af63ee4968472eed11436cf4c03e22` · 46320 bytes — Decision — PF-1 v5 authoritative principle catalogue AP-01…AP-20 (with fixes applied)
- `/Users/georgedekker/Movies/nonagenticai/conveyor/docs/conveyor-strategy-architecture-2026-12-19/00-decisions/02-capability-catalogue-decision.md`
  - sha256 `d77953442e0f22afc5bee0e59a67ccf3c3301a0ad73000f1f1804f615eceb821` · 68634 bytes — Decision — capability catalogue C-01…C-22 (22 defined / 21 active), 7 L1 default domains, facilitation maps A/B (with fixes applied)
- `/Users/georgedekker/Movies/nonagenticai/conveyor/docs/conveyor-strategy-architecture-2026-12-19/00-decisions/03-data-architecture-evolution.md`
  - sha256 `49b1e8aa5db01ad66cfbbc4e473a3871580804ce80621d3ec7a2e91de9d7fb02` · 72791 bytes — Decision — data architecture as-is→to-be; migrations 0226/0227/0228, code-only changes, seeds, contents, units DU1–DU6 (with fixes applied)
- `/Users/georgedekker/Movies/nonagenticai/conveyor/docs/conveyor-strategy-architecture-2026-12-19/00-decisions/04-consistency-audit.md`
  - sha256 `8a0b30da34cbd29102013d68df0fd71d602af4e59ada72caa9f2c5d3ba10a581` · 34618 bytes — Audit + fix logs: consistency audit, §8 audit fixes, §9 final-review fixes (MF/SF/NT)
- `/Users/georgedekker/Movies/nonagenticai/conveyor/docs/conveyor-strategy-architecture-2026-12-19/00-decisions/05-final-review-adversarial.md`
  - sha256 `2155474a7e15eb4b58e0c04ffc651df4e678579dcc72cc8df20b19ac16927b89` · 18743 bytes — Final adversarial review before sign-off — SIGN-OFF WITH CONDITIONS (MF-1…MF-5, SF-1…SF-8)
- `/Users/georgedekker/Movies/nonagenticai/conveyor/docs/conveyor-strategy-architecture-2026-12-19/00-decisions/06-final-review-readiness.md`
  - sha256 `26341b9c0ecee8c6f030c43898584637454263a85cdda8e17e08011ddf9e1c6e` · 20786 bytes — Final readiness review — 26 proposals → canonical unit set, waves, template gaps, owner decisions
- `/Users/georgedekker/Movies/nonagenticai/conveyor/docs/conveyor-strategy-architecture-2026-12-19/01-prior/01-strategy-motivation-report-plan.md`
  - sha256 `d6b3e2839a6a47233bf44eac10fd2ae1ec9eff568d2e1a3bf7a10fa9b6f39000` · 51250 bytes — Prior report + plan (corrected ArchiMate model, disjointment, capability design, CU0–CU8) — superseded where later decisions differ
- `/Users/georgedekker/Movies/nonagenticai/conveyor/docs/conveyor-strategy-architecture-2026-12-19/01-prior/02-strategy-motivation-analysis.md`
  - sha256 `a0052c59459e92dfe736983b14296f29588db7ef510de94925fb32c705bd26ec` · 66431 bytes — Analysis A — Motivation/Strategy inventory, legal trace chains, gaps G-01…G-12, disjointment diagnosis
- `/Users/georgedekker/Movies/nonagenticai/conveyor/docs/conveyor-strategy-architecture-2026-12-19/01-prior/03-app-capability-analysis.md`
  - sha256 `80cdbf6415703733e41667193e60bf37775f9bafd53a1dc27c4daf711fadeec0` · 56611 bytes — Analysis B — product capability design (options, join design, CU1–CU7 BDD skeletons, risks)
- `/Users/georgedekker/Movies/nonagenticai/conveyor/docs/conveyor-strategy-architecture-2026-12-19/02-inputs/01-argument-spec-invariants.md`
  - sha256 `39fc7860e2dc318cd28f27715665f964f73002dfa565fe277f92758381927175` · 17722 bytes — Advocate — case for SPEC §3 P1–P11 as authoritative
- `/Users/georgedekker/Movies/nonagenticai/conveyor/docs/conveyor-strategy-architecture-2026-12-19/02-inputs/02-argument-pf1-architecture-principles.md`
  - sha256 `8c364212e2b975653e6ea0198f4a6b71f4e6ac4e15bc00cf898acb6e024dded4` · 30331 bytes — Advocate — case for PF-1 P1–P10 as authoritative
- `/Users/georgedekker/Movies/nonagenticai/conveyor/docs/conveyor-strategy-architecture-2026-12-19/03-sources/01-deck-togaf-adm-non-agentic.md`
  - sha256 `78d98ffdd240c4d067ba7b8f34314830d1d59bf72d5cc8c198888c767e3016bc` · 32884 bytes — Source transcript — TOGAF ADM - Non-Agentic deck (59/59 slides)
- `/Users/georgedekker/Movies/nonagenticai/conveyor/docs/conveyor-strategy-architecture-2026-12-19/03-sources/02-deck-adm-applied-architecture-capability.md`
  - sha256 `bb8b86c71a08f1b8f8693e024c9decee8b7e62fc518a25360f41386c4ec10d33` · 33318 bytes — Source transcript — ADM Applied on Architecture Capability deck (59/59 slides)
- `/Users/georgedekker/Movies/nonagenticai/conveyor/docs/conveyor-strategy-architecture-2026-12-19/03-sources/03-articles-digest.md`
  - sha256 `24e4351b356d776f641001c0d5f2d39b1c0573c0a3811b3a95c8b673769d562b` · 52886 bytes — Source digest — 8 URLs (7 readable; Horizzon help page JS-only unreadable)
- `/Users/georgedekker/Movies/nonagenticai/conveyor/docs/conveyor-strategy-architecture-2026-12-19/03-sources/04-gemini-model-ideas.md`
  - sha256 `8f4e2c2946756fc23a68be1c8feb31230a19bca725b2b0617a021e89a68b8b30` · 9755 bytes — Source — Gemini-drafted Motivation/Strategy Mermaid models + mapping table (stimulus under critique)
- `/Users/georgedekker/Movies/nonagenticai/conveyor/docs/conveyor-strategy-architecture-2026-12-19/03-sources/05-repo-evidence.md`
  - sha256 `bd1add20654f00f5f9c360dabb24a0b5fe4317d2ad8687c58f2b6a80f2e0b025` · 24761 bytes — Source — read-only repo survey (SPEC/plans/capability/machinery evidence)
- `/Users/georgedekker/Movies/nonagenticai/conveyor/docs/conveyor-strategy-architecture-2026-12-19/ALL-DOCUMENTS.md`
  - sha256 `b0c4ba18d56335739ec719bc9b75d582bc955b95435f6ff56b4bbeb6ac5d9d49` · 639210 bytes — Concatenation of all 16 markdown documents in reading order (for single-file upload)
- `/Users/georgedekker/Movies/nonagenticai/conveyor/docs/conveyor-strategy-architecture-2026-12-19/04-originals/TOGAF-ADM-Non-Agentic-English-Reviewed.pptx`
  - sha256 `36da8e54fe89bb035bfa5c8b1307800fa0bf7f03ddd6fd871493d1e41c5ec5ac` · 556744 bytes — Original source deck (copy; original also in ~/Downloads)
- `/Users/georgedekker/Movies/nonagenticai/conveyor/docs/conveyor-strategy-architecture-2026-12-19/04-originals/ADM-Applied-on-Architecture-Capability.pptx`
  - sha256 `814ad16437b23e22ba0cbce168f56b42a951869857eb87eff5cc73e146547d6e` · 1740302 bytes — Original source deck (copy; original also in ~/Downloads)

## Source files (originals and where they came from)

### Owner decks (originals, copied under `04-originals/`)
- `/Users/georgedekker/Downloads/TOGAF ADM - Non-Agentic - English - Reviewed.pptx` — 59 slides; transcript `03-sources/01-deck-togaf-adm-non-agentic.md` (59/59 slides, 0 missing fragments)
- `/Users/georgedekker/Downloads/ADM Applied on Architecture Capability.pptx` — 59 slides; transcript `03-sources/02-deck-adm-applied-architecture-capability.md` (59/59 slides, 0 missing fragments)

### URLs (8 unique; 9 listed with one duplicate)
| # | URL | Readability / verdict |
|---|---|---|
| 1 | https://help.bizzdesign.com/articles/#!horizzon-help/archimate-strategy-elements | UNREADABLE — JS-rendered shell only; nothing claimed from it |
| 2 | https://www.nilus.be/blog/archimate_metamodel_explained_a_practical_guide_for_architects/ | READABLE |
| 3 | https://bizzdesign.com/blog/business-architecture-with-archimate | READABLE |
| 4 | https://bizzdesign.com/blog/relating-capabilities-strategy-and-business-model | READABLE (listed twice in the original request; one unique URL) |
| 5 | https://bizzdesign.com/blog/business-capabilities-a-complete-guide | READABLE |
| 6 | https://bizzdesign.com/blog/business-architecture-redefined-mapping-bizbokr-archimater | READABLE |
| 7 | https://bizzdesign.com/blog/using-archimate-visualize-togaf-enterprise-continuum | READABLE |
| 8 | https://bizzdesign.com/blog/planning-and-roadmapping-modeling-in-archimate | READABLE |

### Other source material
- Gemini-drafted Motivation/Strategy Mermaid diagrams + ArchiMate mapping table — pasted into the owner conversation 2026-12-19; captured verbatim in `03-sources/04-gemini-model-ideas.md`.
- Read-only repo evidence survey — `03-sources/05-repo-evidence.md` (two Explore passes at worktree HEAD `62564aa679` / origin/main `d1e3b86951`, re-verified at `719bff5352` where decisions cite).
- Working copies of all 16 markdown files also remain at `/Users/georgedekker/Downloads/archimate-*.md` (source of truth for the copies here).

## Plan files and repo source paths referenced (live in the repo, not copied)

Repo root: `/Users/georgedekker/Movies/nonagenticai/conveyor` — baseline `origin/main` `719bff5352` (2026-12-19); decisions originally measured at `d1e3b86951` (line refs to refresh at issue pickup).

**Spec / delivery / conventions**
- `docs/SPEC_V2.md` (§0, §2, §3, §5.8, §8.1–8.6, §10, §13, §14, §15)
- `docs/plans/03-DELIVERY.md` (§ Issue content contract)
- `.github/ISSUE_TEMPLATE/unit.md`
- `.claude/skills/{archimate-modeller,issue-create,bdd-delivery,programme-architect,solution-architect}/SKILL.md`
**Architecture / plans**
- `docs/plans/T9-architecture-capability.md`
- `docs/plans/architecture/capability-model.md`, `programme-architecture.md`, `current-state.md`, `future-state.md`, `plateau-plan.md`, `service-catalogue.md`, `state-by-tranche.md`, `resource-gap-analysis.md`, `data-architecture-review.md`, `data-maturity-roadmap.md`
- `docs/plans/CAPABILITY-PROGRAMME-DOSSIER.md`
- `docs/plans/benefits/BENEFITS-STRATEGY.md`
- `docs/plans/merqi/00-INDEX.md`, `V2-ROADMAP.md`, `M8/strategy-capability.md`, `M0/briefs/M4-marketing-capability.md`, `M2/capability-map.md`
- `docs/plans/00-INDEX.md`
- `docs/design/architecture/data-architecture.md`, `docs/design/architecture/{master-data,data-entities,data-governance,data-lineage-gaps}.json`
- `docs/architecture/p0/models/preliminary_psa.archimate.json`, `docs/architecture/p0/artefacts/{principle_derivation,principle_realization}.json`
**Seeds / data**
- `seed/programme.json`, `seed/programme-definition.json`, `seed/capability.json`, `seed/organisation.json`, `seed/output-standard.json`; NEW `seed/capability-catalogue.json` (to create)
**Code / schema / scripts**
- `crates/domain/src/profile/archimate.rs`
- `crates/store/src/{trace_link.rs,capability.rs,capability_domain.rs,seed_programme.rs,migrate.rs}`, `crates/store/src/architecture.rs`, `crates/store/src/model.rs`
- `crates/actions/src/{architecture.rs,strategy.rs,campaign.rs,model/,capability/}`
- `migrations/0002_domain.sql`, `0009_s08_models.sql`, `0044_plan_spine.sql`, `0054_architecture.sql`, `0144_safe_levels.sql`, `0147_safe_portfolio_governance.sql`, `0187_capability_merge.sql`, `0188_capability_domain_patterns.sql`, `0200_strategy_capability.sql`, `0208_campaign_lead_sales.sql`, `0225_autonomy_ceiling.sql`; proposed NEW `0226_strategy_architecture_join.sql`, `0227_capability_domain_vocabulary.sql`, `0228_drop_business_capability.sql`
- `scripts/check-migration-ledger.py`, `scripts/check-data-architecture.py`, `scripts/check-data-governance.py`, `scripts/build-coverage.py`, `scripts/ci/check-p0-notation.py`, `scripts/ci/build-design-pack.sh`, `scripts/ci/board.py`; NEW `scripts/ci/check-principles.py`
- Tests: `crates/actions/tests/{architecture_phase_review.rs,campaign_lead.rs,approval_policies.rs,safe_work_items.rs,harness_role_skills.rs,skill_allowlists.rs}`
- Repo root: `/Users/georgedekker/Movies/nonagenticai/conveyor` (read-only during this work; baseline `origin/main` `719bff5352`, docs originally measured at `d1e3b86951`)


## Canonical delivery units (from readiness review §1 + MF-4 C-U9; full detail in the decision docs and `06-final-review-readiness.md`)

| Unit | Scope | Depends on | Wave |
|---|---|---|---|
| **P-U1** | Publish PF-1 v5 (AP-01…AP-20), snapshot, SPEC §3 projection, re-issue receipt | owner sign-off (formal) | 1 |
| **C-U1** | `0227` domain vocabulary 9→7 defaults + create-only seed import of 21 active capabilities C-01…C-10, C-12…C-22 + `capabilities.portfolio` | sign-off (O-1…O-4, O-9, O-11, O-12, D-3, D-4) | 1 |
| **C-U2** | Trace bridge `trace_link` END_TYPES 10→18 (code-only) | — | 1 |
| **C-U3** | Model-backed ADM artefacts + staleness gate + Board `subject_kind='model'` | — | 1 |
| **C-U0** | Capability reconciliation docs, SPEC §8.2/D79, map re-point (`framework_targets.rs`, `seed/output-standard.json`, `safe_work_items.rs`, `check-data-architecture.py`) | P-U1 | 1b/2 |
| **P-U2** | AP-## namespace/ID migration + `check-principles.py` lint | P-U1, C-U0 | 2 |
| **C-U9** | Publish programme Motivation/Strategy model core (COA-01…07, VS-01…03 + ST-01…14, 21 active capability elements, Motivation spine, AP-01…20; no bindings) | C-U1, C-U2, C-U3, P-U1 | 2 |
| **C-U4** | `0226` join anchors (composite FKs) + strategy/campaign fields + strict `campaign.create` (needs C-U9) + `campaign.get|list`; update `campaign_lead.rs` callers | C-U2, C-U1, C-U9 (file-sequence with C-U1 on `migrate.rs`/data catalogue) | 2 |
| **C-U5** | `benefits.trace` read incl. `benefit_link` text-ref resolution | C-U2, C-U4 | 3 |
| **C-U7** | `strategy-architect` skill + viewpoints + allowlist tests | C-U2, C-U4, C-U5 | 3 |
| **C-U8** | Console "Motivation & Strategy" tab + benefit rail + Playwright | C-U3, C-U4, C-U5 | 3 |
| **P-U3** | Derivation/realization refresh (20 entries), phase-gate refusal, evidence truth (retired `build-programme-seed.py`, `coverage.json` build product) — absorbs DU5 | P-U2 | 3 |
| **C-U6** | Bind published model to campaigns/benefits/strategy sets + live authoring + committed mirror + binding-completeness check — absorbs DU6 | C-U9, C-U5, C-U7, C-U4, C-U2, C-U3, C-U1, P-U1 | 4 (after C-U7) |
| **DU4** | Contract migration `0228` drop `business_capability` (after one release; re-point tests/scripts listed in D) | C-U0, C-U1/C-U4 shipped | 4 (later release) |

Parallel/sequential rules: Wave 1 = P-U1 · C-U1 · C-U2 · C-U3 (after sign-off). Wave 2 = C-U0, P-U2, C-U9, C-U4 (C-U1→C-U4 file-sequenced: both touch `migrate.rs`, `data-entities.json`, `data-architecture.md`). Wave 3 = C-U5, C-U7, C-U8, P-U3. Wave 4 = C-U6, DU4. Parallel-track programme work **PT-1** (benefit baselines BL-01…05) and **PT-2** (100 live contracts without compliance review) are governed programme work, not delivery units.

## Key decisions in one screen

- **Principles:** PF-1 v5 — **AP-01…AP-20** in a fresh namespace (AP-01–10 system invariants from SPEC §3; AP-11–20 architecture principles from PF-1; AP-11 merges SPEC P1 + PF-1 P1). Governed `architecture_artifact(type='principles_catalog')` superseding v4; SPEC §3 becomes a checked projection; old P# citations migrate by source-namespaced crosswalk.
- **Capabilities:** **C-01…C-22** (22 defined, **21 active** seeded; C-11 DEFERRED excluded until M3) in **7 L1 default domains** (`strategy_architecture`, `programme_benefits`, `organisation_governance`, `delivery_operations`, `market_content`, `measurement_data`, `platform_tools`; tenant-editable defaults). Added C-18 Strategy and motivation modelling, C-19 Architecture governance and compliance, C-20 Capability-based planning, C-21 Benefits realisation management, C-22 Data architecture and ownership. Facilitation: ArchiMate strategy/motivation/core design = C-18 → C-02 → C-19 → C-20 (+ C-21/C-22); TOGAF capability-based development = ADM cycle C-19 (Preliminary/G/H) + C-02 (A–F) + C-18/C-20/C-21/C-22 per domain, planning chain C-18 → C-20 → C-02/C-19 → C-03/C-04/C-09 → C-21; capability catalogue is the planning/reporting unit, 17 envelope projects stay delivery work packages.
- **Data architecture:** no new tables; one `models.*` Motivation/Strategy graph; typed rows authoritative and bound by `trace_link` (END_TYPES 10→18, code-only); `architecture_artifact` delivers hash-bound views; **`0226`** join anchors (composite tenant FKs), **`0227`** domain vocabulary 9→7 (seeded defaults, remap `operations`→`organisation_governance`), **`0228`** drop `business_capability` (later release); code: Board `subject_kind='model'`, artefact validation, `benefits.trace`, `capabilities.portfolio`, `campaign.get|list`, create-only `seed_catalogue` importer change (AP-12/AP-03 bootstrap in O-9/D-9).
- **Baseline:** docs measured at `d1e3b86951`; re-verified at `origin/main` `719bff5352` (2026-12-19); latest migration `0225_autonomy_ceiling.sql` (216 `.sql`); `0217–0222` held by memory lane on `issue/3044-memory-defects`; proposed ids **0226/0227/0228**, re-check and renumber at pickup.
