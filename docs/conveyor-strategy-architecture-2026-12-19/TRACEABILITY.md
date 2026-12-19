# Traceability matrices — derived from the package documents only

**Package:** `docs/conveyor-strategy-architecture-2026-12-19/` · **Issue:** #3100 · **Status:** matrices are derived from the documents; nothing in this file is a new decision or a live re-check.

**How to read.** Source shorthand: `01` = `00-decisions/01-principles-authoritative.md`, `02` = `00-decisions/02-capability-catalogue-decision.md`, `03` = `00-decisions/03-data-architecture-evolution.md`, `04`/`05`/`06` = audit and final reviews, `prior` = `01-prior/02-strategy-motivation-analysis.md` (§3 inventory, §4 chains, §5 gaps), `report-plan` = `01-prior/01-strategy-motivation-report-plan.md`.
**Verified vs claimed.** "Verified" below means **stated with a section citation in a decision or review doc in this package** (line citations in those docs are pinned to `origin/main` `719bff5352` / `d1e3b86951` and are to be refreshed at pickup, NT-1). "Claimed" means stated only in a prior analysis, or labelled `CLAIMED`/`PROPOSED`/`NEW` in the docs; status labels in the source tables are quoted as printed. **No database or repository was re-queried for this file.** Where a family is incomplete or disconnected, an explicit **GAP** row says so; no missing edge was filled by guesswork.

## (a) AP-01…AP-20 ↔ capability citations (`02 §3b`)

Inverted from the capability trace table in `02 §3b` (AP column). `02 §3b` cites 17 of 20 AP IDs; **`AP-05`, `AP-07`, `AP-12` are uncited** (also noted at `06 §4`; non-blocking). AP names are in `01 §2a`; no phantom AP IDs exist (`06 §4`).

| AP | Cited by capabilities | AP | Cited by capabilities |
|---|---|---|---|
| AP-01 | C-10, C-17 | AP-11 | C-02, C-08, C-16, C-18, C-19, C-22 |
| AP-02 | C-03, C-04 | AP-12 | **none — uncited** |
| AP-03 | C-04, C-05, C-06, C-10, C-11, C-19 | AP-13 | C-22 |
| AP-04 | C-07, C-13, C-16, C-21 | AP-14 | C-10, C-13, C-14, C-15 |
| AP-05 | **none — uncited** | AP-15 | C-02, C-04, C-15, C-16, C-18, C-21, C-22 |
| AP-06 | C-09 | AP-16 | C-01, C-20, C-21, C-22 |
| AP-07 | **none — uncited** | AP-17 | C-02, C-05, C-09, C-18, C-19, C-20 |
| AP-08 | C-12 | AP-18 | C-01, C-03, C-19, C-20 |
| AP-09 | C-07, C-20 | AP-19 | C-08, C-12, C-17 |
| AP-10 | C-07 | AP-20 | C-02, C-08, C-09, C-12, C-14, C-15, C-17 |

## (b) C-01…C-22 → domain, VS/stage, GO/OUT, AP, consumer (`02 §3b`, `§3` L1→L2 map)

Domain is from the L1→L2 map in `02 §3`; the rest is printed in `02 §3b`. Pipes inside code spans are escaped (`\|`). `C-11` is DEFERRED and not seeded active.

| ID | Domain | VS stage(s) | Motivation (GO / OUT) | AP | Consumer procedure / metric (AP-09) |
|---|---|---|---|---|---|
| C-01 | programme_benefits | VS-01 ST-01 (ST-03) | GO-09, GO-12; OUT-04 → GO-01 | AP-16, AP-18 | `portfolio.in_flight`, `programmes.*`, `tranches.*`, `baselines.*`; tranche review (continue/pause/stop) |
| C-02 | strategy_architecture | VS-01 ST-02 | GO-09, GO-01; OUT-04 → GO-01 | AP-11, AP-15, AP-17, AP-20 | `architecture.phases_advance`, `architecture.repository_search`, `models.validate\|completeness` |
| C-03 | delivery_operations | VS-01 ST-03 | GO-09, GO-04; OUT-04 → GO-01 | AP-02, AP-18 | `projects.*` lifecycle, `pm.route_gate`; project gate/closure records |
| C-04 | delivery_operations | VS-01 ST-04 | GO-03, GO-01 | AP-02, AP-03, AP-15 | `cards.spec_get\|spec_put` (`work_package_spec`), `runs.start` readiness, `card_done` gate |
| C-05 | organisation_governance | VS-01 ST-03 | GO-01, GO-09 | AP-03, AP-17 | `meetings.open\|close_item`, `architecture.board_decide`; decisions per meeting (B7) |
| C-06 | organisation_governance | VS-01 ST-03 | GO-01, GO-09 | AP-03 | `raci.*`, `positions.*`, `authority.*`; one `A` per capability subject (D72) |
| C-07 | measurement_data | VS-02 ST-05–ST-08 | GO-06, GO-05; OUT-10 → GO-06 | AP-04, AP-09, AP-10 | `metrics.*`, `evals.*`, `kata.*`, `coach.*`; B11 measurement-before-adoption |
| C-08 | platform_tools | VS-01 ST-04 | GO-07 | AP-19, AP-20, AP-11 | `tools.call` → `tool_calls.*`, `tools.usage`; B2 zero-call retirement |
| C-09 | delivery_operations | VS-01 ST-04; VS-02 ST-07 | GO-05, GO-03; OUT-05 → GO-05 | AP-06, AP-17, AP-20 | `dev.*`, `ops.*`, release gate; B3 run to live verify |
| C-10 | market_content | VS-03 ST-09–ST-13 | GO-08; OUT-07 → GO-08 | AP-01, AP-03, AP-14 | `campaign.create`, `lead.capture\|intake\|qualify\|handover`, `strategy.*`; B8 BL-02; `campaign.get\|list` (NEW CU3) |
| C-11 | market_content (DEFERRED) | VS-03 ST-13–ST-14 | GO-08; OUT-07 → GO-08 | AP-03 | `sales.advance\|approve`; **DEFERRED, not seeded active** (merqi ruling 26); no consumer until M3 opens (O-11); excluded from the 21 active rows/planning reads |
| C-12 | market_content | VS-03 ST-11 | GO-08; OUT-07 → GO-08 | AP-08, AP-19, AP-20 | `produce.*`, `media.*`, `documents.*`; B10 BL-04 cost per deliverable |
| C-13 | market_content | VS-03 ST-11 | GO-08 | AP-04, AP-14 | `analyse.*`, `produce.qc`; QC evidence for a gate |
| C-14 | market_content | VS-03 ST-10 | GO-08 | AP-14, AP-20 | `webdesign.*`, `webscraper.*`; redesign artefact for the M5C/W1 gate |
| C-15 | market_content | VS-03 ST-12 | GO-08, GO-10 | AP-14, AP-15, AP-20 | `publish.start\|status`, `site.plan\|publish`; B9 page-spec/publish ledger |
| C-16 | measurement_data | VS-02 ST-06; VS-01 ST-04 | GO-06, GO-01 | AP-04, AP-11, AP-15 | `knowledge.query`, `retrieval.query`, `memory.*`; hit carries pack+layer; lesson needs two evidence refs |
| C-17 | platform_tools | VS-01 ST-04 | GO-11, GO-12 | AP-01, AP-19, AP-20 | `projects.execute`, `channels.*`, `capability_agents.*`; B12 wiring report |
| C-18 | strategy_architecture | VS-01 ST-01, ST-02; VS-03 ST-09 | GO-09, GO-01; OUT-04 → GO-01 | AP-11, AP-15, AP-17 | `models.validate\|publish\|traceability\|impact`, `benefits.trace` (NEW CU4); ADM Phase A/B artefacts; `models.gaps` |
| C-19 | strategy_architecture | VS-01 ST-02 | GO-01; OUT-04 → GO-01 | AP-03, AP-11, AP-17, AP-18 | `architecture.reviews_record`, `architecture.waivers_*`, `board_decide`, `phases_advance`; compliance-review coverage (100 of 151 live contracts lack one — G-07) + refusal counts |
| C-20 | strategy_architecture | VS-01 ST-01, ST-02 | GO-09, GO-04 | AP-09, AP-16, AP-17, AP-18 | `capabilities.list\|get`, `capability_domains.list`, `value_streams.*`, `portfolio.in_flight`; capability→project/benefit read (NEW `capabilities.portfolio`) |
| C-21 | programme_benefits | VS-01 ST-01, ST-04 | GO-04, GO-01; **OUT-04 conflict** — chain 1 says OUT-04 → GO-01 and chain 3 says OUT-04 → GO-04; reconcile in CU7 | AP-04, AP-15, AP-16 | `benefits.*` (profile, baseline, measure, transition, realization_plan, report); tranche review; 13 profiles / 31 measurements (2026-12-16) |
| C-22 | measurement_data | VS-01 ST-02; VS-02 ST-08 | GO-02, GO-12, GO-01 | AP-11, AP-13, AP-15, AP-16 | `data.catalog_list\|ownership_list\|classification_list\|retention_list\|quality_rule_measure\|lineage_query`; `scripts/check-data-architecture.py --check` |

**Unresolved in the source:** `C-21` carries the open **`OUT-04 → GO-01` (chain 1) vs `OUT-04 → GO-04` (chain 3)** conflict (`02 §3b` C-21 row; `06 §4`). It is not resolved here.

## (c) VS-01…VS-03 → ST-01…ST-14 → OUT (source: `01-prior/02 §3.10`; printed in `02 §3b`; status CLAIMED)

Marked **source `01-prior/02 §3.10`** — the prior analysis, not a decision doc; `02 §3b` repeats the same flow. Status as printed in `01-prior/02 §3.10`: CLAIMED (no seeded `value_stream` row; no stages; no model). `VS-01` and `VS-02` are realised as one `value_stream` element each (C-U9), stages are `value_stream` elements with `meta.key='st-xx'`, the SAFe row binds to the element by `trace_link`.

| VS | Name | Stages (in flow order) | Realises (OUT) |
|---|---|---|---|
| VS-01 | Concept-to-realized-benefit | ST-01 Strategy → ST-02 Tactical architecture → ST-03 Project execution → ST-04 Work-package completion | OUT-04 |
| VS-02 | Telemetry-to-configuration improvement | ST-05 Detect/escalate → ST-06 Diagnose (coach/kata) → ST-07 Change → ST-08 Measure & adopt | OUT-10 |
| VS-03 | Brief-to-published campaign/site | ST-09 Strategy + brand set → ST-10 Prospecting/reconnaissance → ST-11 Content plan & production → ST-12 Placement & demand → ST-13 Lead qualification & handover → ST-14 Sales (deferred) | OUT-07 |

## (d) COA-01…COA-07 definitions and documented edges (source: `01-prior/02 §3.11`, §4)

The seven courses of action are model-only elements (`coa-01…coa-07`), no table (`02 §3d`; `03 §3.3`); all seven are required published in C-U9 (`02 §6`). Documented chain edges exist for only `COA-01`, `COA-02`, `COA-06`; the other four are listed as GAP in section (g).

| COA | Definition (`01-prior/02 §3.11`) | Status as printed | Documented edges (from `01-prior/02 §4` chains) |
|---|---|---|---|
| COA-01 | Strategy-first closure (M8 strategy + brand set) | BUILT (PR #2849 merged; receipt pending) | chain 3: `COA-01 -[realization]-> GO-04`; CAP-01 realizes COA-01; chain 4: `COA-01 -[realization]-> GO-08` |
| COA-02 | Pull demand generation (Wave D) | CLAIMED (not delivered) | chain 4: CAP-09…CAP-12 realize COA-02; `COA-02 -[realization]-> GO-08` |
| COA-03 | Content & web publishing (Wave B) | CLAIMED/BUILT partial (receipts pending) | **no edge in any chain — GAP** |
| COA-04 | Organisation & governance spine continuation | CLAIMED/BUILT partial | **no edge in any chain — GAP** |
| COA-05 | Retire legacy w2v services; keep old marketing/sales/growth/Twenty input-only | CLAIMED | **no edge in any chain — GAP** |
| COA-06 | Run the CMMI-5 measurement loop standing | CLAIMED (C1 closed/pending receipt) | chain 2: CAP-04/06/08 realize COA-06; `COA-06 -[realization]-> GO-06` |
| COA-07 | Governed tool estate and single MCP boundary | BUILT/ongoing | **no edge in any chain — GAP** |

## (e) Element ↔ row bindings and uniqueness rule (`02 §3d`; `03 §3.1–§3.3`; `04 §9 SF-4/SF-6`)

| Concept | Typed row / artefact | Model element | Binding mechanism | Uniqueness rule (test/constraint-enforced) | Source |
|---|---|---|---|---|---|
| capability | `capability` (0187), 21 active rows `C-01…C-10`, `C-12…C-22` (`meta.catalogue_id='business'`) | `capability`, `meta.key='c-01'…'c-10'`, `'c-12'…'c-22'` (`c-11` absent until M3) | `trace_link` kind `traces` (row → element); never copied | exactly one active `traces` trace_link per capability row↔element; unique `model_element.meta.key` per model | `02 §3d`; `03 §3.3`; `04 §9 SF-6` |
| value_stream | SAFe `value_stream` row (0144, portfolio-scoped) | `value_stream` element `vs-01…vs-03` | `trace_link` `traces` (row ↔ element) | all 3 rows bound to `vs-xx` elements, zero unbound reported (C-U6 `arch-model-2`; DU6 `data-mirror-2`) | `02 §3d`; `03 §3.3`; `03 §7` DU6 |
| stage | no row (model-only) | `value_stream` element with `meta.key='st-01'…'st-14'` (no `stage` kind) | `value_stream -[composition]-> stage`, `stage -[flow]-> stage` | unique `meta.key` per model | `02 §3d`; `03 §3.1` |
| principle | `architecture_artifact(type='principles_catalog')` entries `axis_a='AP-01'…'AP-20'` (PF-1 v5) + snapshot `catalogue.v5.json` | `principle` element `ap-01…ap-20` with `meta.pf1_entry_uid`, `meta.pf1_version='v5'` | `meta.key` + `meta.pf1_entry_uid` (no entry-level `trace_link`; D-8) | `(tenant_id, artifact_id, axis_a, axis_b)` unique; `governed_asset(kind='principle')` holds no PF-1 duplicate (guard test) | `01 §3`; `03 §3.2`; `03 §3.4` |
| requirement / principle governed asset | `governed_asset(kind='requirement'\|'principle')` | `requirement` / `principle` element | existing `model_element.meta.governed_asset_id` (no duplicate `trace_link` pair); constraints are `requirement` tagged `meta.type='constraint'` | one `governed_asset_id` per element; no entry-level trace end | `03 §3.1`; `04 §6` |
| stakeholder | `stakeholder_profile` (0044, programme/project-scoped) | `stakeholder` element `SH-01…SH-08` | **only** via `model_element.meta.stakeholder_profile_id` when a row exists; **no** `trace_link` end for `stakeholder_profile` (SF-4); a stakeholder element with no row states that | one profile id per element when present | `03 §3.1`; `04 §9 SF-4` |
| campaign → COA | `campaign` row (0208 + 0226 anchors) | `course_of_action` element `coa-01…coa-07` | `trace_link` kind `realises`, written atomically inside `campaign.create` | campaign requires tenant strategy set + published COA element + programme/project (`arch-join-2/3`) | `03 §3.3`, `§4.4`; `02 §6` C-U4 |
| strategy_set → goal | `strategy_set` row (0200 + 0226 anchors) | `goal` element | `trace_link` kind `derives` | set carries programme or portfolio anchor (at most one) | `03 §3.3`; `02 §6` C-U6 |
| benefit_profile ↔ outcome | `benefit_profile` row | `outcome` element | `trace_link` kind `realises` (`outcome → benefit_profile`) + `benefits.trace` text-ref read | unresolved text refs returned `unlinked[]`, never guessed | `03 §3.3`; `02 §6` C-U5/C-U6 |
| project → capability | `project` row | `capability` element | `trace_link` kind `realises` (`project → capability`) | delivery work packages stay projects; link to one or more C-IDs | `02 §4B`; `03 §3.3` |

## (f) Decision `R-##` → unit(s) blocked (`DECISION-REGISTER.md`; `06 §3`)

| Register ID | Legacy refs | Blocks (canonical units) |
|---|---|---|
| R-01 | P §6; D-1; audit 1 | P-U1, P-U2, P-U3 |
| R-02 | P §6; D-1; audit 2 | P-U1, P-U2 |
| R-03 | P §6; audit 3 | P-U3 (compliance scenario) |
| R-04 | C O-1…O-4; D-2; audit 4 | C-U0, C-U1, C-U3, C-U6 |
| R-05 | C O-5; audit 5 | C-U2, C-U1, C-U6 |
| R-06 | C O-6; D-5; audit 6 | C-U3, C-U1, C-U6 |
| R-07 | C O-7; D-5; audit 7 | C-U4, C-U5, C-U8 |
| R-08 | C O-8; audit 8 | C-U7 |
| R-09 | C O-9; D-9; P §6(a); audit 14a | C-U1 |
| R-10 | C O-10; D-10; P §6(b); audit item 14 | C-U1, C-U6, C-U4 (links) |
| R-11 | C O-11; D-11; P §6(c) | C-U1 |
| R-12 | C O-12; D-12; P §6(d) | C-U1, C-U5, C-U6 |
| R-13 | D-3; audit 9 | C-U1 |
| R-14 | D-4; C O-3; audit 10 | C-U1 |
| R-15 | D-6; audit 11 | DU4 |
| R-16 | D-7; audit 12 | P-U3 |
| R-17 | D-8; P §3; audit 13 | P-U2, C-U2, C-U6 |

`C-U9` (added by `04 §9 MF-4`) is not named in any of the 17 rows; its dependencies are units and `P-U1` (`UNITS.md`). Non-blocking prior decisions 9–10 block nothing.

## (g) GAP rows — disconnected families (from the authoring method review; not filled with guesses)

These are measured observations recorded in the authoring method review of this package (findings-method, trace-chain gaps 1–13); they are **not decisions** and are not resolved by this file.

| GAP | Family / item | What is missing | Where it appears |
|---|---|---|---|
| GAP-01 | Stakeholders `SH-01…SH-08` | Zero graph edges in all four chains; the skill pin is `stakeholder -[influence]-> goal`; no `stakeholder_map` edges are planned in C-U9/C-U6 (method gap 4) | `01-prior/02 §3.1`, `§4`; `03 §3.1`; `02 §6` C-U9/C-U6 |
| GAP-02 | Resources `RES-01…RES-14` | Zero `resource -[assignment]-> capability` edges in any chain, though the rule is named (method gap 5) | `01-prior/02 §3.8`, `§4`; `03 §3.1`; `02 §3d` |
| GAP-03 | Constraints `CON-01…CON-08` | Never appear in any chain or in C-U9's acceptance list; no constraint→goal/principle influence edge; modelled as `requirement` tagged `meta.type='constraint'` (method gap 8) | `01-prior/02 §3.7`, `§4`; `03 §3.1`; `02 §6` C-U9 |
| GAP-04 | Goals `GO-02`, `GO-03`, `GO-07`, `GO-09`, `GO-10`, `GO-11`, `GO-12` (7) | Appear in the capability trace table (`02 §3b`) but have no graph edge to drivers/outcomes/COAs in any chain; only `GO-01`, `GO-04`, `GO-05`, `GO-06`, `GO-08` are connected (method gap 7); `GO-05` connects only via `OUT-05`, itself a dangling leaf | `01-prior/02 §3.4`, `§4`; `02 §3b` |
| GAP-05 | Courses of action `COA-03`, `COA-04`, `COA-05`, `COA-07` (4) | Defined but unconnected to capability and goal/outcome in every chain; only `COA-01`, `COA-02`, `COA-06` have realization edges (method gap 9) | `01-prior/02 §3.11`, `§4`; `02 §6` C-U9 |
| GAP-06 | Outcome catalogue `OUT-xx` | Never enumerated; report-plan inventory shows `OUT-02…05`, `OUT-07…10`; `03 §3.1` says only "OUT-xx (including OUT-04, OUT-07, OUT-10)"; C-U9 requires the Motivation spine with no cardinalities (method gap 2) | `01-prior/01` inventory; `03 §3.1`; `02 §6` C-U9 |
| GAP-07 | `OUT-05` dangling leaf | Realizes `GO-05` but no value stream, COA or capability realizes `OUT-05`; `VS-02` realizes only `OUT-10` (method gap 3) | `01-prior/02 §4` chain 2 |
| GAP-08 | `OUT-04` conflict | Chain 1: `OUT-04 -[realization]-> GO-01`; chain 3: `OUT-04 -[realization]-> GO-04`; the decision calls it a conflict to reconcile in CU7 (method gap 1) | `01-prior/02 §4`; `02 §3b` C-21; `06 §4` |
| GAP-09 | Drivers/assessments partly orphaned | Only `DR-02`, `DR-04`, `DR-05`, `DR-07` and `AS-04`, `AS-08` appear in chains; `DR-01`, `DR-03`, `DR-06`, `DR-08`, `DR-09`, `DR-10` and `AS-01`, `AS-02`, `AS-03`, `AS-05`, `AS-06`, `AS-07` have no influence edge (method gap 6) | `01-prior/02 §3.2–§3.3`, `§4` |
| GAP-10 | Requirements `RQ-04`, `RQ-05`, `RQ-07`, `RQ-08`, `RQ-10`, `RQ-11`, `RQ-12` | No edge in any chain; only `RQ-01`, `RQ-02`, `RQ-03`, `RQ-06`, `RQ-09`, `RQ-13`, `RQ-14` appear (method gap 8) | `01-prior/02 §3.6`, `§4` |
| GAP-11 | Principles in the new namespace | Chains use only four SPEC principles as `PR-03`, `PR-04`, `PR-05`, `PR-07`; the other 16 `AP-01…AP-20` entries (including all `AP-11…AP-20`) have no chain edge; `01` requires all 20 derived (B1–B6) and realized (method gap 10) | `01-prior/02 §4`; `01 §2b`, `§5` P-U3 |
| GAP-12 | Business layer | No Business-layer elements (`business_service`, `business_process`, `business_function`, `business_actor`/role) or edges in the proposed programme model; prior `capability-model.md` had 17 business services / 44 application services (method gap 11) | `03 §3.1`; `02 §6` C-U9; `02 §2` |
| GAP-13 | Per-capability realisation and cross-map | Coarse edges (`CAPS -->\|realization\| RQ01 & RQ02`; chain 4 `CAPS -->\|realization\| RQ14 & RQ13`) group capabilities; no capability↔requirement, capability↔COA or capability↔stage cross-map exists; `02 §4B` claims a capability↔stage matrix but no matrix content is in this package (method gap 12) | `01-prior/02 §4`; `02 §4B` |
| GAP-14 | Old namespace throughout chains | Chains cite `PR-##`, `CAP-##`, `COA-N1…COA-N6`; translate via `01 §4a` (SPEC `P#`→`AP-##`; prior `PR-##` = the SPEC `P#` series) and `01-prior/02 §3.9` (CAP-##→C-##, not one-to-one for CAP-05/11/12); every chain must be re-keyed to `C-##`/`AP-##` before publication (method gap 13 / I1) | `01-prior/02 §3.5`, `§3.11`, `§4`; `01 §4a` |
