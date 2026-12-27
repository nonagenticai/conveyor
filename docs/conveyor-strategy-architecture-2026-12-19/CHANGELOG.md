# Change log — enhancement passes and owner decision record, 2026-12-19

**Status:** historical change log. Statements about sign-off pending in the earlier pass sections record
the state at those passes (before sign-off). The owner signed every decision on 2026-12-19 — see the
final section "Owner decision record (2026-12-19)".

Baseline of the enhancement pass: branch `issue/3100-archimate-architecture-docs` at `1dac035a6e` (package commit).
Evidence re-checked against `origin/main` `719bff5352`. **Decision substance was unchanged at that pass;
owner sign-off remained pending then (signed 2026-12-19, see the final section).** Every new recommendation
in the earlier pass is labelled `PROPOSED` or `GAP`; nothing there signs a decision.

## Added

| File | What it adds |
|---|---|
| `ARCHITECTURE-VISION.md` | TOGAF Phase-A-style vision: scope, stakeholders, baseline → target, principles, capabilities, data architecture, ADM coverage and gaps, roadmap, benefits, risks, adoption path (13 sections, 4 diagrams). |
| `DECISION-REGISTER.md` | The 17 canonical owner decisions (`R-01…R-17`; signed by the owner 2026-12-19 — see the Owner decision record below) with recommendations, blocked units, legacy `O-*`/`D-*` crosswalk, sign-off record. |
| `UNITS.md` | The 14 canonical delivery units with aliases, dependencies, waves, migrations, source sections, contract-gap codes; explicit C-U8/C-U9 acceptance sources. |
| `TRACEABILITY.md` | Derived matrices AP↔C, C→domain/VS/GO/OUT/AP/consumer, VS→ST→OUT, COA, element↔row bindings, decision→unit; explicit GAP rows for disconnected families. |
| `GLOSSARY.md` | Canonical ID formats, term definitions, do-not-confuse pairs, undefined-in-package flags. |
| `05-model/` | Draft profile-legal target Motivation/Strategy model (`conveyor-target.archimate.json`: 143 elements, 141 relationships, 4 views), `VIEWPOINTS.md` (6 diagrams), `README.md`, `check_model.py`. Input to C-U9, not published. |
| `03-sources/06-framework-application.md` | Sources → architecture: concepts already applied, 10 highest-value gaps as `PROPOSED` follow-ups, considered-not-adopted list. |
| `build_package.py`, `check_package.py`, `MANIFEST.sha256` | Reproducible generation of `ALL-DOCUMENTS.md`, `INDEX.md` manifest, `FILEPATHS.md`; deterministic checks (hashes, links, anchors, Mermaid fences, ID bounds, self-containment). |

## Corrected (factual, against `origin/main` `719bff5352`; full detail in `00-decisions/04` §10)

- **Line references drifted since `d1e3b86951`:** SPEC §8.1 `:1273`→`:1519`; §8.2 `:1360`/`:1380`/`:1387–1389`→`:1606`/`:1626`/`:1633–1636`; D79 `:2455`→`:2718`; SPEC body P# line list and decisions §15 range; P0 model `p1…p10` `:37-94`, relationships `:147-266`; `claims.json` `:1576`→`:1580`; T9 pointer `:47-50`; glossary terms `1466`→`1471`; P0 models list includes `b_hld` (B/HLD).
- **Readiness record `06`:** reconciled to 14 units (C-U9 added per MF-4), gap counts 149/138, dependencies and waves aligned; migrations corrected to `0226`=C-U4, `0227`=C-U1, `0228`=DU4; decks present in `04-originals/`; 16 source files; `togaf_architecture_phases` test exists (`crates/api/tests/togaf_architecture_phases.rs`); stale line refs removed.
- **Data doc `03`:** corrected the false "0223–0225 renumbered from 0217–0219" sentence; §7 notes which DU entries are merged into canonical units.
- **Capability doc `02`:** corrected the `CU#` legend to an explicit prior→canonical crosswalk; wrong script path in `01` fixed.
- **Headers:** all owner-local Downloads input references in `00-decisions/`, `01-prior/`, `02-inputs/` replaced by package-relative paths.
- **Decks:** 15 divider-slide headings fixed in the first transcript; untranscribed image content summarised for the affected slides (compliance categories, ADM steps, RCDA cycle, architecture levels, artifact chart, radar values); coverage claims corrected.
- **Prior/input docs:** PRIOR INPUT banners; illegal/reversed diagram edges fixed (`serves`→`serving`; outcome→goal; capability→COA); old-ID ambiguity documented, not silently renamed.
- **Review records `04`/`05`/`06`:** REVIEW RECORD banners disposing of historical verdicts; `04 §10` is the change log for the decided docs.
- **Markdown:** bare `|` inside inline code spans on table rows escaped so tables render with the intended columns.

## Open (recorded, not decided)

`OUT-xx` catalogue not enumerated; `OUT-04 → GO-01` vs `GO-04` unresolved; disconnected families
(stakeholders, resources, constraints, several goals/COAs/drivers/assessments/RQs, principles in the new
namespace); no Business-layer elements; C-11 deferred; C-U8 has no story in `02 §6`; RCDA, maturity model,
Skills Framework, compliance categories/waiver cycle, contract chain and Board charter remain
`PROPOSED` follow-ups in `03-sources/06-framework-application.md`; owner sign-off on the 17 decisions.

## Checks

`python3 check_package.py` · `python3 05-model/check_model.py` · corpus scripts re-run after every
content change; results are in the issue #3100 comment for this commit.


## Business architecture pass (2026-12-19, Phase B DRAFT/PROPOSED)

Baseline on the branch: `f52a94c9f9`. **The 17 decided positions are unchanged; owner sign-off
remains pending.** New content is PROPOSED and carries `P-BA-01…P-BA-08`.

- **Added `BUSINESS-ARCHITECTURE.md`** — TOGAF Phase B business architecture: method/scope and
  BIZBOK→ArchiMate mapping; business model/operating model; business actors `BA-01…BA-11`, roles
  `BR-01…BR-38` and RACI accountability matrix (target cells marked, R/C/I gaps explicit);
  capability catalogue crosswalk; value streams/stages plus the **capability × stage matrix**
  (closes the earlier gap from `02 §3b` text); business services `BS-01…BS-22` (21 active,
  `BS-11` deferred; new `BS-18…BS-22` for `C-18…C-22`); functions `BF-01…BF-14`; processes
  `BP-01…BP-19`; objects `BO-01…BO-21`; contracts/measures; architecture-capability Phase B
  deliverables; TOGAF Phase B artefact coverage; `P-BA-01…P-BA-08`; verified model/views.
- **Added `docs/architecture/conveyor-strategy/`** — conveyor ArchiMate tool project:
  `manifest.json`, `models/business_hld.archimate.json` (DRAFT Phase B: 162 elements, 314
  relationships, 5 `archimate_view` objects; profile-legal under `conveyor-archimate-3.2-v1`;
  `C-11`/`BS-11` and `ST-14` excluded from active edges), one binding
  (`business_capability_map`) plus four unbound draft views (`view-business-footprint`,
  `view-functional-decomposition`, `view-actor-role-process`, `view-value-stream-process`;
  the seeded `artifact_type` standard lacks `business_footprint`, `functional_decomposition` and `value_stream_stages` — P-BA-08), `README.md`.
  Checked offline by `python3 scripts/model-artefacts.py --check --project CONVEYOR-STRATEGY`.
- **Added `05-model/BUSINESS-VIEWPOINTS.md`** (8 Mermaid diagrams) and
  **`05-model/check_business_model.py`** (business family/C-11/endpoint/relationship/source
  checks).
- **Updated** `ARCHITECTURE-VISION.md` §6/§8, `TRACEABILITY.md` (h.1–h.5 and GAP-12/13 notes),
  `GLOSSARY.md` (business ID families/terms), `DECISION-REGISTER.md` §2a (PROPOSED positions
  only), `03-sources/06-framework-application.md` (row 10 and Table A), `05-model/README.md`,
  `INDEX.md`, `UNITS.md` (no new canonical unit), `build_package.py` (reading order + outside path).
- **Verification:** `python3 scripts/model-artefacts.py --check --project CONVEYOR-STRATEGY` → 0;
  `bash scripts/ci/tests/architecture_sources.sh` → 0; `05-model/check_business_model.py` → 0;
  `05-model/check_model.py` → 0; `build_package.py` then `check_package.py` → 0.

### Open after this pass

Owner sign-off on the 17 decisions and on `P-BA-01…P-BA-08`; KPI set, Board charter, compliance
categories/waiver cycle, contract chain, RCDA process and Business Model Canvas remain
GAP/PROPOSED; RACI R/C/I seats and most target accountable seats for C-18…C-22 are unassigned;
Live `models.*` publish/render/approval is not performed (draft only); source conflicts carried in
`BUSINESS-ARCHITECTURE.md` §14 (campaign/lead presence, W1, `ops.host_*`, OUT-04 edge).

## Owner decision record (2026-12-19)

Owner decision interview, 2026-12-19; **decision date and adoption date 2026-12-19** for every
decision recorded. No new element, model or publication was added in this pass.

- **`DECISION-REGISTER.md`** — §1 statuses → `signed 2026-12-19`; new §1a records the owner outcome
  for `R-01…R-17` (deviations: R-02 fold `DP-1…DP-13` into v5; R-03 no waiver, refactor reports to
  GitHub issues; R-04 adopt full with a GitHub issue; R-05 SAFe vs ArchiMate value stream distinct;
  R-06 TOGAF capability-based planning operating model; R-12/R-14 no seed import — DB is truth;
  R-15 drop and refactor; R-17 add the trace meta column); §2a `P-BA-01…P-BA-08` → owner-decided
  with outcomes; new §2b framework and carried-gap decisions (Table B #2/#3/#6/#7, Table C,
  GAP-06, GAP-08, disconnected families, source conflicts); §3 sign-off record filled
  (`Owner`, `2026-12-19`, `2026-12-19`).
- **`BUSINESS-ARCHITECTURE.md`** — status banner `DECIDED — owner, 2026-12-19`; §3/§3.3 RACI
  adoption and seat assignment (derive and create new roles and RACI in the conveyor development
  programme); §6–§9 catalogues decided; §10/§11/§12 statuses; §13 rewritten as the owner decisions
  on `P-BA-01…P-BA-08` plus directions and remaining gaps; §14 publication route (separate Phase B
  draft; 3 `artifact_type` rows via DB/migration) and source-conflict direction.
- **`03-sources/06-framework-application.md`** — Table A rows updated; Table B owner dispositions
  (all ten adopted; #6 taxonomy + metadata; #7 extend profile with `plateau`; #1 RCDA; #2
  maturity; #3 Skills Framework; #4/#5 governance/compliance/contract chain; #8/#9 KPI/heat map;
  #10 Business layer); Table C dispositions (BMC, three-horizon, SWOT/Balanced Scorecard,
  Enterprise Continuum, industry templates, strategic-workshop sequence adopted).
- **`ARCHITECTURE-VISION.md`** — status owner-signed; §5 trace meta column (R-17); §8 ADM table
  rows for the decided follow-ups; §12 rewritten as the recorded decisions and adoption path.
- **`TRACEABILITY.md`** — GAP-06 (author OUT catalogue now), GAP-08 (both `OUT-04` goal edges),
  GAP-12/13 and disconnected-family dispositions recorded; (h) heading owner-decided.
- **`GLOSSARY.md`**, **`05-model/README.md`**, **`05-model/BUSINESS-VIEWPOINTS.md`**,
  **`INDEX.md`**, **`UNITS.md`**, **`docs/architecture/conveyor-strategy/README.md`** — statuses
  and terms updated (BMC, capability-based planning, plateau, continuous vs non-continuous
  organisation, trace meta column).

### Open after this pass

Follow-up unit issues approved by the owner (Business-layer extension of C-U9/C-U6 with new roles
and RACI; RCDA; maturity + Skills Framework; taxonomy + metadata standard; plateau profile
extension; Table C artefacts; DB-not-seed refactor and drops; governance integration; OUT
catalogue and graph edges; R-03 refactor issues; R-17 trace meta column; R-02 DP fold; R-04 full
adoption issue). Live `models.*` publish/render/approval is not performed (model stays an offline
draft).

## Architecture buildout slice #3119 (2026-12-21)

- **`05-model/OUT-CATALOGUE.md`** (NEW) — DRAFT OUT catalogue authored from the package sources.
  Confirmed labels: `OUT-04` (O3 every decision auditable), `OUT-05` (O5 conveyor runs itself),
  `OUT-07` (O8 marketing and sales run on governed runs), `OUT-10` (O11 configuration changes
  measured). Undefined ids (`OUT-02`, `OUT-03`, `OUT-08`, `OUT-09`; `OUT-01`/`OUT-06`/`OUT-11`+
  unnamed) stay explicit GAP and are not modelled; the 12 `seed/programme-definition.json`
  operational outcomes are mapped only where a source states the id.
- **`05-model/conveyor-target.archimate.json`** — the four OUT elements carry confirmed
  `meta.catalogue_status`, `meta.operational_outcome` and `meta.label_source`; both `OUT-04` goal
  edges are added (`out-04 -[realization]-> go-01`, `out-04 -[realization]-> go-04`, GAP-08); the
  source-grounded edge pass adds 71 `resource -[assignment]-> capability` edges (RES-01…10,
  RES-14 via `capability-model.md` §4 + `01-prior/02` §3.8) and `dr-02→go-01`, `as-03→go-01` (P0
  model `d1`, `d2`) and `dr-08→go-11` (`01-principles-authoritative.md` §2b structural tenant-isolation derivation cell).
  Model: 143 elements, 217 relationships (was 141); views updated (motivation 56, strategy 115
  connections).
- **`05-model/check_model.py`** — requires the full confirmed OUT catalogue (four elements with
  CONFIRMED status/operational outcome/source) and `OUT-CATALOGUE.md`; rejects any undefined
  `out-*` id as explicit GAP (never modelled).
- **`05-model/README.md`**, **`05-model/VIEWPOINTS.md`**, **`TRACEABILITY.md`**, **`GLOSSARY.md`** —
  counts, relationship table, resolved GAP-06/GAP-08 and remaining GAP reasons updated.
- **`scripts/ci/tests/out_catalogue_edges.sh`** (NEW) — `OUTG.1` OUT catalogue, `OUTG.2` both
  `OUT-04` goal edges, `OUTG.3` source-grounded edge pass and no-invented-pair checks.

Verification: `bash scripts/ci/tests/out_catalogue_edges.sh OUTG.1|OUTG.2|OUTG.3`,
`python3 docs/conveyor-strategy-architecture-2026-12-19/check_package.py`,
`python3 docs/conveyor-strategy-architecture-2026-12-19/05-model/check_model.py`.

## Architecture buildout slice #3116 (2026-12-21)

- **`05-model/STRATEGY-ARTEFACTS.md`** (NEW) — DRAFT Table C strategy artefacts authored from
  the package sources (owner decision 2026-12-19, `DECISION-REGISTER.md` §2b; Table C):
  `TABC.1` Business Model Canvas by planning horizon (3 canvases `H1…H3` × 9 blocks, slide 55
  prompts, `key_activities` → `capability` from articles §4; cells stay GAP); `TABC.2`
  three-horizon planning (slide 54 table) plus SWOT and Balanced Scorecard `[T]` templates
  (4+4 slots, all GAP; no invented targets); `TABC.3` strategic-workshop sequence (4 inputs,
  3 workshops × 3 items, BMC spans Workshops 1 and 2, slide 56 notes blank; slide 53 column
  geometry confirmed from `04-originals/`); `TABC.4` Enterprise Continuum (ABB / SBB /
  deployed solutions; 3 ArchiMate approaches; `application_function` TC-GAP-07) and industry
  capability templates (BIAN, Business Architecture Guild references; 5-step method;
  `C-01…C-22` unchanged). 9 gaps `TC-GAP-01…TC-GAP-09`; reference package content only — no
  model element or edge, table or migration.
- **`05-model/check_strategy_artefacts.py`** (NEW) — offline checker (structure, counts,
  source-sourced wording, no-invented-content GAP rule, profile facts 32 kinds / 11
  relationships, no legacy principle ids; optional path argument for negative fixtures).
- **`check_package.py`** — runs `05-model/check_strategy_artefacts.py` as part of the package
  check.
- **`05-model/README.md`**, **`05-model/VIEWPOINTS.md`** (new section (g)), **`TRACEABILITY.md`**
  (new section (i)), **`GLOSSARY.md`** (ID format, terms, do-not-confuse pairs), **`INDEX.md`**
  (document map) and **`BUSINESS-ARCHITECTURE.md`** §12 — counts, pointers and gaps updated.
- **`scripts/ci/tests/table_c_artefacts.sh`** (NEW) — `TABC.1`–`TABC.4` harness with negative
  fixtures.

Verification: `bash scripts/ci/tests/table_c_artefacts.sh TABC.1|TABC.2|TABC.3|TABC.4`,
`python3 docs/conveyor-strategy-architecture-2026-12-19/05-model/check_strategy_artefacts.py`,
`python3 docs/conveyor-strategy-architecture-2026-12-19/check_package.py`,
`python3 docs/conveyor-strategy-architecture-2026-12-19/05-model/check_model.py`.

## Architecture buildout slice #3121 (2026-12-21)

- **`05-model/KPI-HEATMAP-VIEW.md`** (NEW) — DRAFT package content authored from the package
  sources for the three `P-BA-05` follow-ups the owner adopted on 2026-12-19 (`DECISION-REGISTER.md`
  §2a, §2b; Table B #8/#9; `BUSINESS-ARCHITECTURE.md` §10, §12, §13):
  - `KPI.1` **architecture KPI/measure set** under `C-07`/`C-19`/`C-20` — deck 1/2 slide 49
    objective, 8 critical success factors, 7 example indicators `KPI-01…KPI-07` with indicator,
    frequency, method and target columns (every unsourced value explicit GAP — no target
    invented), plus 5 grounded measures present today (`BUSINESS-ARCHITECTURE.md` §10).
  - `KPI.2` **capability heat-map criteria** (articles §4, §5) — fill colour = rolled-up total IT
    cost (operational run cost + change investment, customer-usage allocation); line width =
    weighted strategic importance; assessment criteria cost, strategic importance, maturity,
    efficiency, priority, complexity, adaptability; 9 named required-data items; five-step method
    cross-referenced to `STRATEGY-ARTEFACTS.md` §4.3.
  - `KPI.3` **Goal/Objective/Service view** — 12 goals `GO-01…GO-12` linked to the 21 active
    business services through the stated `business_service -[realization]-> capability` edges
    (`BUSINESS-ARCHITECTURE.md` §6) and capability `meta.goals` (`00-decisions/02` §3b): 37
    derived links, `BS-11` deferred and excluded, service metric per goal GAP; no direct
    service→goal edge invented.
  - 8 gaps `KPI-GAP-01…KPI-GAP-08`; reference package content only — no model element, edge,
    view, table, migration or live `models.*` call (both models unchanged: 143/217/4 and
    162/314/5).
- **`05-model/check_kpi_heatmap_view.py`** (NEW) — offline checker (structure, counts, source
  wording, no-invented-target GAP rule, required-data names, the Goal↔Service matrix recomputed
  from the two models, unchanged model counts, no legacy principle ids; optional path argument
  for negative fixtures).
- **`check_package.py`** — runs `05-model/check_kpi_heatmap_view.py` as part of the package check.
- **`05-model/README.md`**, **`05-model/VIEWPOINTS.md`** (new section (h) Goal/Objective/Service
  view), **`TRACEABILITY.md`** (new section (j)), **`GLOSSARY.md`** (ID family, terms,
  do-not-confuse pairs), **`BUSINESS-ARCHITECTURE.md`** §10–§12, **`INDEX.md`** — counts, pointers
  and gaps updated.
- **`scripts/ci/tests/arch_kpi_heatmap_view.sh`** (NEW) — `KPI.1`–`KPI.3` harness with negative
  fixtures.

Verification: `bash scripts/ci/tests/arch_kpi_heatmap_view.sh KPI.1|KPI.2|KPI.3`,
`python3 docs/conveyor-strategy-architecture-2026-12-19/05-model/check_kpi_heatmap_view.py`,
`python3 docs/conveyor-strategy-architecture-2026-12-19/check_package.py`,
`python3 docs/conveyor-strategy-architecture-2026-12-19/05-model/check_model.py`,
`python3 docs/conveyor-strategy-architecture-2026-12-19/05-model/check_business_model.py`.

## Architecture buildout slice #3157 (2026-12-21)

- **`05-model/ADM-PHASES.md`** (NEW) — DRAFT ADM phase coverage content authored from the
  package and repository sources (`ADMC.1`–`ADMC.3`):
  - `ADMC.1` **Phase D** — technology baseline (18 items) and technology target (12 items) in the
    profile's four Technology kinds; populated `technology_standards` catalogue artefact
    (`catalog`, phase `d`, plateau `hld`, 20 entries `TS-01…TS-20`) grounded in `Cargo.toml`,
    `rust-toolchain.toml`, `Dockerfile`, `compose.yaml`, `migrations/README.md`, ADRs and
    `crates/domain/src/profile/archimate.rs`; 4 gaps `ADM-D-GAP-01…ADM-D-GAP-04`.
  - `ADMC.2` **Phase E** — one reconciliation mapping every prior `COA-N1…COA-N6` to canonical
    `COA-01…COA-07` or explicit GAP (6 explicit GAP, sources cited); populated `gap_analysis`
    matrix (`G-01…G-12`) and `candidate_solutions` catalogue (`COA-01…COA-07`, realizing
    capabilities/goals recomputed from the model; four COAs explicit GAP-05); 9 gaps
    `ADM-E-GAP-01…ADM-E-GAP-09`.
  - `ADMC.3` **Phase H** — 7 change triggers, change unit `CHG-01` with populated
    `architecture_change_request` and `architecture_requirement` artefacts, prepared
    `request_for_architecture` contract (prepared, live-pending; Lean Canvas content GAP); 4 gaps
    `ADM-H-GAP-01…ADM-H-GAP-04`. **Phase A** — prepared Statement of Architecture Work
    (prepared, live-pending approval; no approval claimed), populated `stakeholder_map` matrix
    (8 entries `SH-01…SH-08`, every edge cell explicit GAP — GAP-01) and `requirements_catalog`
    (22 entries: 14 RQ with type GAP, 8 CON typed `constraint` — GAP-03); 7 gaps
    `ADM-A-GAP-01…ADM-A-GAP-07`.
  - 24 gap rows `ADM-D/E/H/A-GAP-*`; prepared package content only — no model element or edge
    (model unchanged 143 elements / 217 relationships / 4 views; `sh-`/`con-` edge-less), no
    live row, contract, approval, table or migration.
- **`05-model/ADM-PHASE-ARTEFACTS.json`** (NEW) — DRAFT machine-readable companion
  (`schema: adm-phase-artefacts/v1`) for the page.
- **`05-model/check_adm_phases.py`** (NEW) — offline checker (seeded artefact standard, contract
  kinds, source resolution, model-edge recomputation, version grounding, unchanged model counts,
  no-invented-content and prepared/live-pending rules, no legacy principle ids; optional JSON
  path argument for negative fixtures).
- **`check_package.py`** — runs `05-model/check_adm_phases.py` as part of the package check.
- **`ARCHITECTURE-VISION.md`** §8 rows for Phase A, D, E, H and Requirements management updated
  to the authored status; §2 GAP-01 note updated. **`TRACEABILITY.md`** Resolution (#3157) rows
  for GAP-01/GAP-03/GAP-05 and new section (k). **`05-model/README.md`**, **`GLOSSARY.md`**,
  **`INDEX.md`** — pointers, ID family, terms and do-not-confuse pairs updated.
- **`scripts/ci/tests/adm_phase_coverage.sh`** (NEW) — `ADMC.1`, `ADMC.2`, `ADMC.3` harness with
  negative fixtures.

Verification: `bash scripts/ci/tests/adm_phase_coverage.sh ADMC.1|ADMC.2|ADMC.3`,
`python3 docs/conveyor-strategy-architecture-2026-12-19/05-model/check_adm_phases.py`,
`python3 docs/conveyor-strategy-architecture-2026-12-19/check_package.py`,
`python3 docs/conveyor-strategy-architecture-2026-12-19/05-model/check_model.py`.

## Session 30 live acts — gap register refreshed 2026-12-25

- **`05-model/ADM-PHASE-ARTEFACTS.json`**, **`05-model/ADM-PHASES.md`** — gap register updated
  against `docs/evidence/architecture-buildout/session-30-live-acts-2026-12-25/`: 9 rows close
  live-executed 2026-12-25 `ADM-A-GAP-01`, `ADM-A-GAP-06`, `ADM-C-GAP-05`, `ADM-D-GAP-04`,
  `ADM-E-GAP-09`, `ADM-H-GAP-04`, `ADM-P-GAP-04`, `ADM-P-GAP-05`, `ADM-P-GAP-07`; 11 rows stay
  open live-pending with what remains. 53 rows = **42 closed / 11 open**.
- **`05-model/check_adm_phases.py`** — classifies the 9 live-executed rows (`closed 2026-12-25`)
  and pins 42 closed / 11 live-pending.
- **`scripts/ci/tests/adm_phase_coverage.sh`**, **`scripts/ci/tests/arch_maturity_reassessment.sh`**
  — pins updated to the session-30 closure state.
- **`docs/architecture/programme/manifest.json`** — status `published`, content_hash
  `2bceed08d38296c53c455c6c8a67d997298763c6a242e79996098fc2e73f4308` (published version 2);
  `scripts/check-programme-model-mirror.py` and `scripts/ci/tests/arch_programme_model_bindings.sh`
  accept the measured published state. **`docs/architecture/conveyor-strategy/README.md`** —
  validated, publish refused 422 (329,083 bytes over the 262,144-byte cap; cap raised locally to
  512 KiB), Business-layer model publish and Board decision pending.
