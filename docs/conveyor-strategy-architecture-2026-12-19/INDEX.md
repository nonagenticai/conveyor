# Conveyor strategy, motivation & business architecture — document package (2026-12-19)

**Status:** decision content complete in `00-decisions/01–03`; **owner-signed 2026-12-19** — 17 canonical decisions and the Phase B positions decided (decision date and adoption date 2026-12-19; `DECISION-REGISTER.md` §1a, §2a, §2b). No repo code, branch or PR was created from this package; the follow-up unit issues approved by the owner are opened on #3100.
**GitHub rollup issue:** https://github.com/nonagenticai/conveyor/issues/3100 (#3100)

## Purpose

This package is the decision pack for conveyor's ArchiMate 3.2 Motivation + Strategy and business architecture evolution: the evolved principle catalogue PF-1 v5 (`AP-01…AP-20`), the capability catalogue (`C-01…C-22` in the 2026-12-19 decision record; 24 active `C-01…C-24` after the 2026-12-27 owner decisions, in 7 L1 domains), the value streams (`VS-01…VS-03`, stages `ST-01…ST-14`) and courses of action (`COA-01…COA-07`), and the data-architecture evolution (migrations `0226`–`0228`, no new tables). It is the TOGAF Phase-A vision plus the 17 owner decisions awaiting sign-off and the 14 canonical delivery units, with the review trail and source material kept for challenge only.

## Reading paths

| Reader | Read in order |
|---|---|
| **Owner / Board** (~20 min) | 1. `ARCHITECTURE-VISION.md` (one read: scope, stakeholders, baseline→target, principles, capabilities, data, ADM coverage and gaps, roadmap, benefits, risks, decisions requested). 2. `DECISION-REGISTER.md` (all 17 decisions, status, recommendation, blocks, sign-off fields). 3. "§1 Decision" and the risks/guardrails sections of `00-decisions/01`, `02`, `03`. Stop there; `04`/`05`/`06`, prior, inputs and sources are the review trail unless you challenge a claim. |
| **Delivery splitter** | 1. `UNITS.md` (14 canonical units, absorbs/aliases, dependencies, waves, migrations, contract-gap codes). 2. Each unit's story and `@verify`: `02 §6` (C-U0…C-U9), `01 §5` (P-U1…P-U3), `01-prior/01 §8` + `01-prior/03 §5` for C-U8, `03 §7` for DU4. 3. Repo contract docs (`docs/plans/03-DELIVERY.md`, `.github/ISSUE_TEMPLATE/unit.md`, `scripts/ci/board.py`) and `06 §6` exact paths/test names. 4. `DECISION-REGISTER.md` for the decisions blocking each unit. Skip the audits. |
| **Architect** | 1. `ARCHITECTURE-VISION.md`, then `BUSINESS-ARCHITECTURE.md` (Phase B, owner-decided 2026-12-19) and `TRACEABILITY.md` (matrices and GAP rows). 2. `01-prior/02` §3–§4 (inventory and trace chains). 3. `01 §2a–§2b` (AP catalogue), `02 §3` (C catalogue, domains, VS/ST/COA), `03 §3` (target graph, identifiers, relationships), `03 §4` schema SQL and `03 §3.4` readers. 4. `03-sources/05-repo-evidence.md` and `03-sources/03-articles-digest.md`; re-verify line references at issue pickup (pinned to `origin/main` `719bff5352` / `d1e3b86951`). |

## Document map

| File / directory | Role (one line) |
|---|---|
| `ARCHITECTURE-VISION.md` | TOGAF Phase-A vision: purpose/scope/boundary, stakeholders, baseline→target, principles, capability catalogue, data architecture, ADM coverage + GAPS, roadmap, benefits, risks, decisions requested, references. |
| `BUSINESS-ARCHITECTURE.md` | TOGAF Phase B business architecture (owner-decided 2026-12-19): business model/operating model, actors/roles/RACI, services/functions/processes/objects, capability×stage matrix, contracts/measures, Phase B deliverable coverage, `P-BA-01…P-BA-08` decided; model companion in `docs/architecture/conveyor-strategy/` and `05-model/BUSINESS-VIEWPOINTS.md`. |
| `DECISION-REGISTER.md` | The 17 canonical owner decisions as `R-01…R-17` (signed by the owner 2026-12-19; decision and adoption dates 2026-12-19; owner outcomes incl. deviations §1a), each with recommendation, blocks, legacy crosswalk; Phase B positions §2a and framework/carried-gap decisions §2b; the two non-blocking prior decisions (answered/deferred). |
| `UNITS.md` | The 14 canonical delivery units: scope, absorbs/aliases (prior CU#/DU1–6), dependencies, waves, migrations, source §, remaining contract gaps; explicit C-U8/C-U9 acceptance sources. |
| `TRACEABILITY.md` | Matrices derived only from the docs: AP↔C, C→domain/VS/GO/OUT/AP/consumer, VS→ST→OUT, COA edges, element↔row bindings, R-##→units; explicit GAP rows for disconnected families. |
| `GLOSSARY.md` | Terms, canonical ID formats, do-not-confuse pairs; undefined-in-package terms flagged where they appear. |
| `CHANGELOG.md` | What the 2026-12-19 enhancement pass added, corrected and left open, plus the owner decision record of 2026-12-19. |
| `00-decisions/` | The three decisions — `01-principles-authoritative.md` (P), `02-capability-catalogue-decision.md` (C), `03-data-architecture-evolution.md` (D) — and the review trail `04-consistency-audit.md`, `05-final-review-adversarial.md`, `06-final-review-readiness.md` (reviews are not decisions; `06` was reconciled to the 14-unit set and corrected migrations on 2026-12-19 — see `04 §10` and `UNITS.md`; the files are historical snapshots authored before the 2026-12-19 owner sign-off and keep their pre-sign-off wording). |
| `01-prior/` | Prior report/plan (`01`), Analysis A Motivation/Strategy inventory + chains (`02`), Analysis B capability design (`03`) — source inventory; superseded where later decisions differ. |
| `02-inputs/` | The two advocates: `01` for SPEC §3 invariants, `02` for PF-1 architecture principles. |
| `03-sources/` | Deck transcripts `01`–`02` (59/59 slides each), `03-articles-digest.md` (8 URLs, 7 readable), `04-gemini-model-ideas.md` (stimulus under critique — illegal kinds/edges), `05-repo-evidence.md` (read-only repo survey), `06-framework-application.md` (sources→architecture: applied vs proposed follow-up). |
| `04-originals/` | The two original `.pptx` owner decks (copies), with transcripts in `03-sources/`. |
| `05-model/` | DRAFT profile-legal target Motivation/Strategy model input to C-U9 (not published; no `content_hash`): `conveyor-target.archimate.json`, `OUT-CATALOGUE.md`, `STRATEGY-ARTEFACTS.md` (Table C strategy artefacts), `KPI-HEATMAP-VIEW.md` (architecture KPI set, capability heat-map criteria, Goal/Objective/Service view), `ADM-PHASES.md` and `ADM-PHASE-ARTEFACTS.json` (ADM phase coverage content Phase D/E/H/A, #3157: technology baseline/target + `technology_standards` catalogue; COA-N reconciliation + `gap_analysis`/`candidate_solutions`; change triggers/unit + prepared `request_for_architecture`; prepared Statement of Architecture Work + `stakeholder_map` + `requirements_catalog`; prepared, live-pending), `VIEWPOINTS.md` (8 Mermaid viewpoints — (a)–(f) model, (g) Table C template, (h) Goal/Objective/Service view), `README.md`, `check_model.py`, `check_strategy_artefacts.py`, `check_kpi_heatmap_view.py`, `check_adm_phases.py`; plus Phase B companions `BUSINESS-VIEWPOINTS.md` (8 Mermaid viewpoints) and `check_business_model.py`; the Phase B model project is `docs/architecture/conveyor-strategy/`. |
| `ALL-DOCUMENTS.md` | Single-file concatenation of the markdown documents in reading order (generated by `build_package.py`). |
| `MANIFEST.sha256` | SHA-256 manifest of all package content files (generated by `build_package.py`). |
| `FILEPATHS.md` | Repo-relative index of package files (generated by `build_package.py`). |
| `build_package.py`, `check_package.py` | Package build (manifest, concatenation, INDEX manifest block) and deterministic checks (links, mermaid, ID bounds, self-containment). |

## Canonical units and sign-off

- **Canonical 14-unit summary:** `UNITS.md` — P-U1, P-U2, P-U3, C-U0…C-U9, DU4; canonical set = `06 §1` as amended by `04 §9 MF-4` (C-U9); migrations `0226`=C-U4, `0227`=C-U1, `0228`=DU4; parallel tracks PT-1/PT-2 are not units.
- **Sign-off status:** `DECISION-REGISTER.md` — all 17 canonical decisions signed by the owner 2026-12-19 (decision date and adoption date 2026-12-19), Phase B positions `P-BA-01…P-BA-08` and Table B/C dispositions decided; deviations in §1a; adoption path in `ARCHITECTURE-VISION.md` §12; follow-up unit issues opened on #3100 as issue-contract bodies (`python3 scripts/ci/board.py --contract-body <body>` / `--dor`).

## Source URLs (8 unique; captured in `03-sources/03-articles-digest.md`)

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

## Manifest (bytes · sha256; generated — do not edit between the markers)

<!-- BEGIN GENERATED MANIFEST -->
| File | Bytes | SHA-256 (first 16) |
|---|---:|---|
| `ARCHITECTURE-VISION.md` | 51474 | `e2884824f039437c…` |
| `BUSINESS-ARCHITECTURE.md` | 104391 | `3263a0486f338d47…` |
| `DECISION-REGISTER.md` | 21927 | `7433b96112bb58ab…` |
| `UNITS.md` | 12546 | `3edc7f1ec5f6bdf5…` |
| `TRACEABILITY.md` | 55313 | `276333a32c59db38…` |
| `GLOSSARY.md` | 50213 | `401ce2d75fa94389…` |
| `CHANGELOG.md` | 23419 | `4ab34d4963fb117b…` |
| `00-decisions/01-principles-authoritative.md` | 51532 | `59bfbf2379f06a82…` |
| `00-decisions/02-capability-catalogue-decision.md` | 76138 | `476066349028a31f…` |
| `00-decisions/03-data-architecture-evolution.md` | 76966 | `e74546c66d0a243b…` |
| `00-decisions/04-consistency-audit.md` | 41154 | `e7841d0c668c50e2…` |
| `00-decisions/05-final-review-adversarial.md` | 19859 | `f42ebf8078dd54c4…` |
| `00-decisions/06-final-review-readiness.md` | 23403 | `ba27389ed1c256f7…` |
| `01-prior/01-strategy-motivation-report-plan.md` | 53898 | `5d878f66d63c676f…` |
| `01-prior/02-strategy-motivation-analysis.md` | 71580 | `de71bc1805126cdc…` |
| `01-prior/03-app-capability-analysis.md` | 58914 | `994f9bd78747fe48…` |
| `02-inputs/01-argument-spec-invariants.md` | 18275 | `f9124e1263dc342f…` |
| `02-inputs/02-argument-pf1-architecture-principles.md` | 30873 | `83d04c5ce79adaaa…` |
| `03-sources/01-deck-togaf-adm-non-agentic.md` | 37439 | `c3d8fc7b103c4b9f…` |
| `03-sources/02-deck-adm-applied-architecture-capability.md` | 38510 | `bb89db0c39596ddb…` |
| `03-sources/03-articles-digest.md` | 53204 | `d6650bd56a110c78…` |
| `03-sources/04-gemini-model-ideas.md` | 9976 | `3b614cb7bb1f373e…` |
| `03-sources/05-repo-evidence.md` | 24906 | `b88fa42179ec8e83…` |
| `03-sources/06-framework-application.md` | 13300 | `77f2c2a58a840e88…` |
| `05-model/ADM-PHASES.md` | 221064 | `75f65e990fbb7c1a…` |
| `05-model/BUSINESS-VIEWPOINTS.md` | 30763 | `f7eeec194b6a2495…` |
| `05-model/KPI-HEATMAP-VIEW.md` | 32863 | `62bbdea64fbb8027…` |
| `05-model/OUT-CATALOGUE.md` | 6196 | `9db50d39aa7d12e8…` |
| `05-model/README.md` | 41776 | `e1ec08d7356b3244…` |
| `05-model/STRATEGY-ARTEFACTS.md` | 28422 | `8d30d555b187648e…` |
| `05-model/VIEWPOINTS.md` | 38866 | `5fd2c28db1b13a47…` |
| `05-model/ADM-PHASE-ARTEFACTS.json` | 587730 | `8f8f4671c5c089bd…` |
| `05-model/conveyor-target.archimate.json` | 220199 | `a94f563b91c11174…` |
<!-- END GENERATED MANIFEST -->
