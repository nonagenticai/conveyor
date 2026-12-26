# Traceability matrices — derived from the package documents only

**Package:** `docs/conveyor-strategy-architecture-2026-12-19/` · **Issue:** #3100 · **Status:** matrices are derived from the documents; nothing in this file is a new decision or a live re-check.

**How to read.** Source shorthand: `01` = `00-decisions/01-principles-authoritative.md`, `02` = `00-decisions/02-capability-catalogue-decision.md`, `03` = `00-decisions/03-data-architecture-evolution.md`, `04`/`05`/`06` = audit and final reviews, `prior` = `01-prior/02-strategy-motivation-analysis.md` (§3 inventory, §4 chains, §5 gaps), `report-plan` = `01-prior/01-strategy-motivation-report-plan.md`.
**Verified vs claimed.** "Verified" below means **stated with a section citation in a decision or review doc in this package** (line citations in those docs are pinned to `origin/main` `719bff5352` / `d1e3b86951` and are to be refreshed at pickup, NT-1). "Claimed" means stated only in a prior analysis, or labelled `CLAIMED`/`PROPOSED`/`NEW` in the docs; status labels in the source tables are quoted as printed. **No database or repository was re-queried for this file.** Where a family is incomplete or disconnected, an explicit **GAP** row says so; no missing edge was filled by guesswork.

**Scope boundary (expected, not a GAP).** The matrices trace conveyor's ADM and governance for the enterprise's own architecture records; they do not trace the TOGAF standard's own evolution (The Open Group Architecture Forum, how TOGAF's own artefacts change). The artefacts are there; the framework's governance is missing.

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

These are measured observations recorded in the authoring method review of this package (findings-method, trace-chain gaps 1–13); they were **not decisions** before 2026-12-19; the owner's dispositions recorded 2026-12-19 are noted after the table and in `DECISION-REGISTER.md` §2b.

| GAP | Family / item | What is missing | Where it appears |
|---|---|---|---|
| GAP-01 | Stakeholders `SH-01…SH-08` | Zero graph edges in all four chains; the skill pin is `stakeholder -[influence]-> goal`; no `stakeholder_map` edges are planned in C-U9/C-U6 (method gap 4) | `01-prior/02 §3.1`, `§4`; `03 §3.1`; `02 §6` C-U9/C-U6 |
| GAP-02 | Resources `RES-01…RES-14` | Zero `resource -[assignment]-> capability` edges in any chain, though the rule is named (method gap 5) | `01-prior/02 §3.8`, `§4`; `03 §3.1`; `02 §3d` |
| GAP-03 | Constraints `CON-01…CON-08` | Never appear in any chain or in C-U9's acceptance list; no constraint→goal/principle influence edge; modelled as `requirement` tagged `meta.type='constraint'` (method gap 8) | `01-prior/02 §3.7`, `§4`; `03 §3.1`; `02 §6` C-U9 |
| GAP-04 | Goals `GO-02`, `GO-03`, `GO-07`, `GO-09`, `GO-10`, `GO-11`, `GO-12` (7) | Appear in the capability trace table (`02 §3b`) but have no graph edge to drivers/outcomes/COAs in any chain; only `GO-01`, `GO-04`, `GO-05`, `GO-06`, `GO-08` are connected (method gap 7); `GO-05` connects only via `OUT-05`, itself a dangling leaf | `01-prior/02 §3.4`, `§4`; `02 §3b` |
| GAP-05 | Courses of action `COA-03`, `COA-04`, `COA-05`, `COA-07` (4) | Defined but unconnected to capability and goal/outcome in every chain; only `COA-01`, `COA-02`, `COA-06` have realization edges (method gap 9) | `01-prior/02 §3.11`, `§4`; `02 §6` C-U9 |
| GAP-06 | Outcome catalogue `OUT-xx` | Never enumerated; report-plan inventory shows `OUT-02…05`, `OUT-07…10`; `03 §3.1` says only "OUT-xx (including OUT-04, OUT-07, OUT-10)"; C-U9 requires the Motivation spine with no cardinalities (method gap 2). **Owner 2026-12-19: author the full OUT catalogue from sources now before C-U9 publishes; four labels confirmed; undefined ids stay explicit GAP** | `01-prior/01` inventory; `03 §3.1`; `02 §6` C-U9 |
| GAP-07 | `OUT-05` dangling leaf | Realizes `GO-05` but no value stream, COA or capability realizes `OUT-05`; `VS-02` realizes only `OUT-10` (method gap 3) | `01-prior/02 §4` chain 2 |
| GAP-08 | `OUT-04` conflict | Chain 1: `OUT-04 -[realization]-> GO-01`; chain 3: `OUT-04 -[realization]-> GO-04`; the decision called it a conflict to reconcile in CU7 (method gap 1). **Owner 2026-12-19: keep both edges — `OUT-04 → GO-01` and `OUT-04 → GO-04`** | `01-prior/02 §4`; `02 §3b` C-21; `06 §4` |
| GAP-09 | Drivers/assessments partly orphaned | Only `DR-02`, `DR-04`, `DR-05`, `DR-07` and `AS-04`, `AS-08` appear in chains; `DR-01`, `DR-03`, `DR-06`, `DR-08`, `DR-09`, `DR-10` and `AS-01`, `AS-02`, `AS-03`, `AS-05`, `AS-06`, `AS-07` have no influence edge (method gap 6) | `01-prior/02 §3.2–§3.3`, `§4` |
| GAP-10 | Requirements `RQ-04`, `RQ-05`, `RQ-07`, `RQ-08`, `RQ-10`, `RQ-11`, `RQ-12` | No edge in any chain; only `RQ-01`, `RQ-02`, `RQ-03`, `RQ-06`, `RQ-09`, `RQ-13`, `RQ-14` appear (method gap 8) | `01-prior/02 §3.6`, `§4` |
| GAP-11 | Principles in the new namespace | Chains use only four SPEC principles as `PR-03`, `PR-04`, `PR-05`, `PR-07`; the other 16 `AP-01…AP-20` entries (including all `AP-11…AP-20`) have no chain edge; `01` requires all 20 derived (B1–B6) and realized (method gap 10) | `01-prior/02 §4`; `01 §2b`, `§5` P-U3 |
| GAP-12 | Business layer | No Business-layer elements in the **decided** programme model; the Phase B model exists in `docs/architecture/conveyor-strategy/` and `BUSINESS-ARCHITECTURE.md` (see (h)). **Owner 2026-12-19: adopt the Business layer by extending C-U9/C-U6 (`P-BA-01`); separate Phase B draft with 3 DB-created `artifact_type` rows (`P-BA-08`)** | `03 §3.1`; `02 §6` C-U9; `02 §2`; `BUSINESS-ARCHITECTURE.md` §14 |
| GAP-13 | Per-capability realisation and cross-map | Coarse edges group capabilities; the capability↔stage matrix is supplied from `02 §3b` text and **owner-adopted 2026-12-19 (`P-BA-04`)** (`BUSINESS-ARCHITECTURE.md` §5; h.1–h.3); capability↔requirement / capability↔COA edges remain as in the Motivation/Strategy model (method gap 12) | `01-prior/02 §4`; `02 §4B`; `BUSINESS-ARCHITECTURE.md` §5 |
| GAP-14 | Old namespace throughout chains | Chains cite `PR-##`, `CAP-##`, `COA-N1…COA-N6`; translate via `01 §4a` (SPEC `P#`→`AP-##`; prior `PR-##` = the SPEC `P#` series) and `01-prior/02 §3.9` (CAP-##→C-##, not one-to-one for CAP-05/11/12); every chain must be re-keyed to `C-##`/`AP-##` before publication (method gap 13 / I1) | `01-prior/02 §3.5`, `§3.11`, `§4`; `01 §4a` |


**Owner dispositions (2026-12-19).** GAP-06: author the full OUT catalogue from sources now before C-U9 publishes (four labels confirmed; undefined ids stay explicit GAP). GAP-08: keep both edges `OUT-04 → GO-01` and `OUT-04 → GO-04`. GAP-01…05 and 09…11: source-grounded follow-up pass — author edges only from stated sources; no invented edges; the rest stays GAP. GAP-12: the Business layer is adopted (`P-BA-01`; extend C-U9/C-U6). GAP-13: the capability × stage matrix is owner-decided (`P-BA-04`). Source conflicts (C-10 campaign/lead, W1, `ops.host_*`): resolved under the architecture reshape — the new architecture reshapes parts of the implemented programme and surfaces issues for the programme; architecture governance joins the governance & compliance capability developed 2026-12-18, alongside risk management.

**Resolution (#3119, 2026-12-21).** GAP-06: the OUT catalogue is authored in `05-model/OUT-CATALOGUE.md`; the four documented labels (`OUT-04`, `OUT-05`, `OUT-07`, `OUT-10`) are confirmed with sources and operational-outcome labels, and the undefined ids named only by an inventory/narrative range (`OUT-02`, `OUT-03`, `OUT-08`, `OUT-09`) stay explicit GAP with no element or edge. GAP-08: both `OUT-04 → GO-01` (chain 1) and `OUT-04 → GO-04` (chain 3) are in the model. GAP-01…05, 09…11: the source-grounded edge pass added only source-stated pairs — 71 resource → capability `assignment` edges from `docs/plans/architecture/capability-model.md` §4 via `01-prior/02` §3.8, plus `dr-02 → go-01` and `as-03 → go-01` (P0 model `d1`, `d2`) and `dr-08 → go-11` (`00-decisions/01-principles-authoritative.md` §2b structural tenant-isolation derivation cell) — and leaves the rest GAP with the reason recorded in `05-model/README.md`. The model then had 143 elements and 217 relationships (263 after the 2026-12-22 session-19 edge pass).

**Resolution (#3116, 2026-12-21).** The Table C strategy artefacts (Business Model Canvas by planning horizon; three-horizon planning, SWOT and Balanced Scorecard; strategic-workshop sequence; Enterprise Continuum and industry capability templates) are authored in `05-model/STRATEGY-ARTEFACTS.md` as reference package content — no model element or edge, table, migration or profile change; every unsourced cell is an explicit GAP `TC-GAP-01…TC-GAP-09`; the `C-01…C-22` capability vocabulary is unchanged. Matrices are in (i).

**Resolution (#3157, 2026-12-21) — GAP-01, GAP-03, GAP-05.** (State at 2026-12-21; for GAP-01/GAP-03/GAP-05/GAP-10 superseded by the session-19 resolution at the end of this section.) The ADM phase coverage content is authored in `05-model/ADM-PHASES.md` and `05-model/ADM-PHASE-ARTEFACTS.json` (#3157; DRAFT package content, not live; prepared items live-pending; model was 143 elements / 217 relationships / 4 views; no element or edge added at that pass).

| GAP | Resolution (#3157, 2026-12-21) | Status after |
|---|---|---|
| GAP-01 | `stakeholder_map` matrix content authored in `05-model/ADM-PHASES.md` §4.2: all 8 entries `SH-01…SH-08` with their `01-prior/02 §3.1` definitions and the `ARCHITECTURE-VISION.md` §2 concern→view `[N]` framing. No source states a stakeholder relationship pair (the skill pin `stakeholder -[influence]-> goal` is a legal kind, not a pair), so every edge cell is an explicit GAP and no graph edge is added; `sh-01…sh-08` remain edge-less in the model | GAP-01 remains an explicit edge GAP; the `stakeholder_map` content is populated with explicit sourced GAPs |
| GAP-03 | (state at 2026-12-21; superseded 2026-12-22: RQ types assigned, 8 constraint edges authored) `requirements_catalog` content authored in `05-model/ADM-PHASES.md` §4.3: 14 requirements `RQ-01…RQ-14` plus 8 constraints `CON-01…CON-08` typed `constraint` (`01-prior/02 §3.7`); no source assigns one of `SPEC_V2.md` §8.1's four types to an RQ (RQ types explicit GAP); no source states a constraint→goal/principle pair, so `con-01…con-08` stay edge-less in the model | GAP-03 remains an explicit edge GAP; the requirements catalog is populated |
| GAP-05 | (state at 2026-12-21; superseded 2026-12-22: 24 realization edges, COA-N rows CLOSED) Phase E COA content authored in `05-model/ADM-PHASES.md` §2: prior `COA-N1…COA-N6` reconciled to canonical `COA-01…COA-07` or explicit GAP (6 explicit GAP rows, `ADM-E-GAP-01…06`); populated `gap_analysis` (`G-01…G-12`) and `candidate_solutions` (`COA-01…COA-07`, realizing capabilities/goals recomputed from the model); `COA-03`, `COA-04`, `COA-05` and `COA-07` still have no realization edge | GAP-05 remains for `COA-03`/`COA-04`/`COA-05`/`COA-07` (explicit GAP in `candidate_solutions`, `ADM-E-GAP-07`); the two COA schemes are reconciled and Phase E content is populated |

**Resolution (session 19, 2026-12-22) — GAP-01, GAP-03, GAP-05, GAP-10 closed.** Owner decision 2026-12-22: close the offline ADM gaps by authored content. The DRAFT model `05-model/conveyor-target.archimate.json` is 143 elements / 270 relationships / 4 views (24 COA realization edges, 11 stakeholder `influence` edges, 8 constraint `influence` edges and 3 requirement edges added; 7 further resource `assignment` edges per `capability-model.md` §4 complete RES-03 → C-13/C-14/C-15 and RES-07 → C-10/C-12/C-13/C-14). GAP-01: eleven `stakeholder -[influence]-> goal` edges (`SH-01`→`GO-04`, `GO-09`; `SH-02`→`GO-04`; `SH-03`→`GO-01`; `SH-04`→`GO-09`, `GO-12`; `SH-05`→`GO-03`, `GO-05`; `SH-06`→`GO-11`; `SH-07`→`GO-05`; `SH-08`→`GO-08`). GAP-03: eight `CON → goal/principle` `influence` edges and the RQ types (`ADM-A-GAP-03` closed). GAP-05: `COA-03`, `COA-04`, `COA-05`, `COA-07` now have capability and goal realization edges (`ADM-E-GAP-07` closed); the six prior `COA-N` rows are CLOSED dispositions (`ADM-E-GAP-01…06`). GAP-10: `RQ-04`→`GO-01`, `RQ-11`→`GO-11`, `RQ-12`→`AP-14` added (`ADM-A-GAP-05` closed). The Lean Canvas (`ADM-H-GAP-03`), the Phase E `project_context_diagram` / `benefits_diagram` (`ADM-E-GAP-08`) and the Phase A `driver_goal_objective` / `solution_concept` (`ADM-A-GAP-07`) are authored. Seven rows remain live-pending (`ADM-A-GAP-01`, `ADM-A-GAP-06`, `ADM-D-GAP-04`, `ADM-E-GAP-09`, `ADM-H-GAP-01`, `ADM-H-GAP-02`, `ADM-H-GAP-04`).

## (h) Business architecture trace matrices (owner-decided 2026-12-19; `BUSINESS-ARCHITECTURE.md`; `docs/architecture/conveyor-strategy/`)

Derived only from the Phase B business model (`models/business_hld.archimate.json`: 164 elements, 318 relationships, 5 views). These matrices are adopted by the owner on 2026-12-19 (decision date and adoption date 2026-12-19; `DECISION-REGISTER.md` §2a; `P-BA-01…P-BA-08`); the model stays an offline draft until the follow-up units land. `C-11`/`BS-11` and `ST-14` are deferred and absent.

### (h.1) Business service `BS-nn` ↔ capability `C-nn` (realization; 21 active)

| BS | Business service | Capability |
|---|---|---|
| BS-01 | Portfolio and programme management | C-01 |
| BS-02 | Enterprise architecture design (ADM) | C-02 |
| BS-03 | Project delivery | C-03 |
| BS-04 | Work-package completion | C-04 |
| BS-05 | Decision forums | C-05 |
| BS-06 | Accountability assignment (RACI) | C-06 |
| BS-07 | Measurement and improvement | C-07 |
| BS-08 | Tool governance | C-08 |
| BS-09 | Software delivery and operations | C-09 |
| BS-10 | Marketing | C-10 |
| BS-12 | Content production | C-12 |
| BS-13 | Content analysis | C-13 |
| BS-14 | Website review and redesign | C-14 |
| BS-15 | Web presence | C-15 |
| BS-16 | Knowledge and memory | C-16 |
| BS-17 | Agent integration | C-17 |
| BS-18 | Strategy and motivation modelling | C-18 |
| BS-19 | Architecture governance and compliance | C-19 |
| BS-20 | Capability-based planning | C-20 |
| BS-21 | Benefits realisation management | C-21 |
| BS-22 | Data architecture and ownership | C-22 |

### (h.2) Business function `BF-nn` ↔ capability `C-nn` (realization; 14 functions)

| BF | Function | Capabilities |
|---|---|---|
| BF-01 | Strategy and architecture design | C-02, C-18 |
| BF-02 | Architecture governance and compliance | C-19 |
| BF-03 | Programme, portfolio and capability planning | C-01, C-20 |
| BF-04 | Benefits realisation management | C-21 |
| BF-05 | Project delivery management | C-03 |
| BF-06 | Work-package delivery | C-04 |
| BF-07 | Decision and accountability management | C-05, C-06 |
| BF-08 | Measurement and improvement | C-07 |
| BF-09 | Tool governance | C-08 |
| BF-10 | Software delivery and operations | C-09 |
| BF-11 | Marketing and market content | C-10, C-12, C-13, C-14, C-15 |
| BF-12 | Knowledge and memory | C-16 |
| BF-13 | Agent integration | C-17 |
| BF-14 | Data architecture and ownership | C-22 |

### (h.3) Business process `BP-nn` ↔ value-stream stage `ST-nn` and service `BS-nn` (realization; 19 processes)

| BP | Process | Stages | Services |
|---|---|---|---|
| BP-01 | Strategy, portfolio and tranche definition | ST-01 | BS-01, BS-20, BS-21 |
| BP-02 | Architecture development (ADM) cycle | ST-02 | BS-02, BS-18 |
| BP-03 | Architecture governance, compliance and waiver | ST-02 | BS-19 |
| BP-04 | Capability-based planning and portfolio review | ST-01, ST-02 | BS-20, BS-01 |
| BP-05 | Project chartering, baseline and closure | ST-03 | BS-03 |
| BP-06 | Delivery-item completion | ST-04 | BS-04 |
| BP-07 | Software delivery, release and rollback | ST-04, ST-07 | BS-09 |
| BP-08 | Decision forum sitting | ST-03 | BS-05 |
| BP-09 | Position, authority and RACI assignment | ST-03 | BS-06 |
| BP-10 | Tranche review and continuation decision | ST-01 | BS-01, BS-21 |
| BP-11 | Benefits baseline, transition and realisation | ST-01, ST-04 | BS-21 |
| BP-12 | Measurement, coach and kata improvement loop | ST-05, ST-06, ST-07, ST-08 | BS-07 |
| BP-13 | Tool governance and broker invocation | ST-04 | BS-08 |
| BP-14 | Knowledge query, lesson and memory promotion | ST-04, ST-06 | BS-16 |
| BP-15 | Strategy and brand set authoring and approval | ST-09 | BS-10, BS-18 |
| BP-16 | Campaign, content, publication and lead qualification | ST-09, ST-10, ST-11, ST-12, ST-13 | BS-10, BS-12, BS-13, BS-14, BS-15 |
| BP-17 | Incident, runbook and postmortem response | ST-07 | BS-09 |
| BP-18 | Agent task execution through MCP | ST-04 | BS-17 |
| BP-19 | Data architecture and ownership governance | ST-02, ST-08 | BS-22 |

### (h.4) Business object `BO-nn` ← accessed by process `BP-nn` (access, reversed index)

| BO | Object | Accessed by processes |
|---|---|---|
| BO-01 | Portfolio, programme and tranche | BP-01, BP-04, BP-05, BP-10 |
| BO-02 | WBS, baseline, register and dependency | BP-05, BP-10 |
| BO-03 | Benefit profile, link and transition | BP-01, BP-04, BP-10, BP-11 |
| BO-04 | Work-package specification and card | BP-06, BP-07 |
| BO-05 | Run, step and approval | BP-06, BP-07, BP-18 |
| BO-06 | Evidence and proof | BP-06, BP-07, BP-12, BP-13, BP-17, BP-18 |
| BO-07 | Architecture artifact | BP-02, BP-03 |
| BO-08 | Architecture contract, compliance review and waiver | BP-02, BP-03 |
| BO-09 | Model, element, relationship and view | BP-02 |
| BO-10 | Governance body, meeting and decision | BP-03, BP-08 |
| BO-11 | Position, authority, delegation and RACI | BP-08, BP-09 |
| BO-12 | Capability, domain and value-stream catalogue | BP-01, BP-02, BP-04 |
| BO-13 | Strategy set, claim and brand identity | BP-15, BP-16 |
| BO-14 | Campaign, lead and sales transition | BP-16 |
| BO-15 | Tool, toolkit, binding and tool call | BP-13 |
| BO-16 | Procedure, knowledge pack and lesson | BP-14 |
| BO-17 | Document and content asset | BP-14, BP-16 |
| BO-18 | Data entity catalogue and ownership record | BP-02, BP-19 |
| BO-19 | Governed programme definition document | BP-01, BP-11 |
| BO-20 | Incident and runbook record | BP-17 |
| BO-21 | Metric, eval and benchmark record | BP-11, BP-12 |

### (h.5) Role `BR-nn` → process `BP-nn` and actor `BA-nn` → role `BR-nn` (assignment)

| Role | Processes |
|---|---|
| BR-01 | BP-01, BP-10 |
| BR-02 | BP-11, BP-10, BP-01 |
| BR-03 | BP-01, BP-04, BP-10 |
| BR-04 | BP-02, BP-03, BP-04, BP-15, BP-19 |
| BR-05 | BP-02 |
| BR-06 | BP-12 |
| BR-07 | BP-05 |
| BR-08 | BP-12 |
| BR-09 | BP-12 |
| BR-10 | BP-17, BP-07 |
| BR-11 | BP-06 |
| BR-12 | BP-09, BP-08 |
| BR-13 | BP-09 |
| BR-14 | BP-03, BP-06 |
| BR-15 | BP-08 |
| BR-16 | BP-03, BP-08 |
| BR-17 | BP-03, BP-08 |
| BR-18 | BP-11 |
| BR-19 | BP-19 |
| BR-20 | BP-13 |
| BR-21 | BP-14 |
| BR-22 | BP-18 |
| BR-23 | BP-07 |
| BR-24 | BP-07 |
| BR-25 | BP-02, BP-15 |
| BR-26 | BP-15, BP-16 |
| BR-27 | BP-16 |
| BR-28 | BP-16 |
| BR-29 | BP-16 |
| BR-30 | BP-16 |
| BR-31 | BP-01, BP-10 |
| BR-32 | BP-01, BP-10 |
| BR-33 | BP-05 |
| BR-34 | BP-03 |
| BR-35 | BP-17 |
| BR-36 | BP-02 |
| BR-37 | BP-01, BP-02 |
| BR-38 | BP-01, BP-10 |

Actor→role assignments are in the model (`ba-nn -[assignment]-> br-nn`, 31 edges).

---

## (i) Table C strategy artefacts — decision → authored artefact → source (owner-decided 2026-12-19; authored #3116)

Derived from `DECISION-REGISTER.md` §2b and `03-sources/06-framework-application.md` Table C; authored in `05-model/STRATEGY-ARTEFACTS.md` (DRAFT package content, not a live `architecture_artifact`; no schema change, no model element or edge). Profile facts: `conveyor-archimate-3.2-v1`, 61 element kinds / 11 relationships with the registry matrix; `application_function` is a profile kind since the 2026-12-22 decision (`TC-GAP-07` closed).

### (i.1) Table C decision → authored artefact

| Table C row | Decision (2026-12-19) | Scenario | Authored in | Gaps |
|---|---|---|---|---|
| Business Model Canvas by planning horizon | ADOPTED | `TABC.1` | `STRATEGY-ARTEFACTS.md` §1 — 3 canvases `H1…H3` × 9 blocks; slide 55 prompts; `key_activities` → `capability` (articles §4) | TC-GAP-01, TC-GAP-02 |
| Three-horizon planning | ADOPTED | `TABC.2` | `STRATEGY-ARTEFACTS.md` §2.1 — 3 horizons × Shared/Department strategy (cells blank in deck, GAP) | TC-GAP-01 |
| SWOT and Balanced Scorecard | ADOPTED | `TABC.2` | `STRATEGY-ARTEFACTS.md` §2.2–§2.3 — 4+4 `[T]` template slots, all content/targets GAP | TC-GAP-03, TC-GAP-04 |
| Strategic-workshop sequence | ADOPTED | `TABC.3` | `STRATEGY-ARTEFACTS.md` §3 — 4 inputs, 3 workshops × 3 items, BMC spans Workshops 1 and 2, notes blank | TC-GAP-05 |
| Enterprise Continuum: ABB, SBB, deployed solutions | ADOPTED | `TABC.4` | `STRATEGY-ARTEFACTS.md` §4.1–§4.2 — 3 levels, 3 ArchiMate approaches | TC-GAP-06, TC-GAP-07 |
| Industry capability templates — BIAN, Business Architecture Guild | ADOPTED (reference) | `TABC.4` | `STRATEGY-ARTEFACTS.md` §4.3 — 2 references, 5-step method; vocabulary unchanged | TC-GAP-08 |

### (i.2) Source → artefact matrix

| Source evidence | Artefact use |
|---|---|
| deck 1/2 slide 53; `04-originals/` slide 53 shape columns (x = 685800 / 3448050 / 6210300 / 8972550) | workshop sequence: 4 inputs, 3 workshops × 3 items; BMC spans Workshops 1 and 2 |
| deck 1/2 slide 54 | three horizons `H1`/`H2`/`H3`; Shared strategy / Department strategy columns (cells blank) |
| deck 1/2 slide 55 + slide note | 9 Canvas blocks with 9 prompts; "Use one canvas for each planning horizon." |
| deck 1/2 slide 56 | workshop notes blank |
| articles §3 | Canvas built on ArchiMate with element labels; assessments (Balanced Scorecards, SWOT analyses, scenario analyses) as starting point |
| articles §4 | `key_activities` box → key capabilities (`capability`) |
| articles §5 | BIAN and Business Architecture Guild generic/industry capability templates; 5-step method |
| articles §7 | Enterprise Continuum ABB / SBB / deployed solutions; 3 ArchiMate approaches; "plateaus" not used |
| `DECISION-REGISTER.md` §2b; `03-sources/06-framework-application.md` Table C | adoption of every Table C row on 2026-12-19 |
| `BUSINESS-ARCHITECTURE.md` §2 | source-stated conveyor inputs (value proposition, tenants/product applications, three surfaces, commercial-model GAP) — `[N]` candidates only, not horizon-allocated |

### (i.3) Horizon × Canvas block matrix (27 cells, all GAP)

| Block key | `H1` | `H2` | `H3` |
|---|---|---|---|
| `key_partners` | GAP | GAP | GAP |
| `key_activities` | GAP (anchor `capability`; cell content not invented) | GAP | GAP |
| `value_propositions` | GAP | GAP | GAP |
| `customer_relationships` | GAP | GAP | GAP |
| `customer_segments` | GAP | GAP | GAP |
| `key_resources` | GAP | GAP | GAP |
| `channels` | GAP | GAP | GAP |
| `cost_structure` | GAP | GAP | GAP |
| `revenue_streams` | GAP | GAP | GAP |

No source assigns conveyor content to a horizon cell; nothing is invented.

### (i.4) Strategic-workshop sequence matrix

| Stage | Items | Source |
|---|---|---|
| Inputs | Ambition; Vision; Public policy; Market | slides 53 |
| Workshop 1 | Three horizons; Business Model Canvas; Power grid | slides 53 |
| Workshop 2 | Business Model Canvas; Target operating model; Business blueprint | slides 53 |
| Workshop 3 | Adaptive architecture; Value stream map; Capability map | slides 53 |
| Rule | The Business Model Canvas spans Workshops 1 and 2. | slides 53 |
| Notes | blank | slide 56 |

### (i.5) Enterprise Continuum: levels × ArchiMate approaches (articles §7)

| Approach | ABB / SBB modelling | Conveyor profile fit |
|---|---|---|
| 1 New architectures | physical `application_component` assigned to logical `application_component` modelled as `application_function` | profile-compatible since 2026-12-22 — `application_function` is a kind of the 61-kind profile (TC-GAP-07 closed) |
| 2 An additional layer | logical `application_component` realized by physical application components modelled as `artifact` | profile-compatible (`application_component`, `artifact`, `realization`) |
| 3 Separate models | logical and physical `application_component` as two specializations (IT4IT) | profile-compatible (`application_component`, `specialization`) |
| Deployed solutions | third Continuum level; modelling approach promised in a final article not in the sources | GAP (TC-GAP-06) |

### (i.6) Industry capability template references

| Reference | Source | Status |
|---|---|---|
| BIAN | articles §5 step 2 (banking industry template) | reference only — no content copied; no banking tenant (TC-GAP-08) |
| Business Architecture Guild | articles §5 step 2 (generic and industry capability templates) | reference only — no content copied; no mapping to `C-01…C-22` (TC-GAP-08) |

---

## (j) Architecture KPI set, capability heat-map criteria and Goal/Objective/Service view (owner-decided 2026-12-19; authored #3121)

Derived from `DECISION-REGISTER.md` §2a (`P-BA-05`) and §2b (Table B #8/#9); `03-sources/06-framework-application.md` Table B #8/#9; `BUSINESS-ARCHITECTURE.md` §10, §12, §13; deck 1/2 slide 49; articles §4, §5; authored in `05-model/KPI-HEATMAP-VIEW.md` (DRAFT package content, not a live `architecture_artifact`; no schema change, no model element, edge or view). Both models: the Motivation/Strategy model 143 elements / 270 relationships / 4 views after the 2026-12-22 edge passes (263 after session 19; 217 at the #3121 pass), the Phase B model 164 elements / 318 relationships / 5 views.

### (j.1) Decision → authored artefact

| Decision (2026-12-19) | Scenario | Authored in | Gaps |
|---|---|---|---|
| Table B #8 — Architecture KPI set (D1 S49; D2 S49) | `KPI.1` | `KPI-HEATMAP-VIEW.md` §1 — 1 objective, 8 critical success factors, 7 example indicators `KPI-01…KPI-07`, 5 grounded measures; every frequency/method/target GAP (no target invented) | KPI-GAP-01, KPI-GAP-02 |
| Table B #9 / articles §4, §5 — Capability heat-map assessment | `KPI.2` | `KPI-HEATMAP-VIEW.md` §2 — cost (colour), strategic importance (line width), maturity + efficiency/priority/complexity/adaptability; 9 required-data items; five-step method | KPI-GAP-03…KPI-GAP-06 |
| `P-BA-05` — Goal/Objective/Service view (`BUSINESS-ARCHITECTURE.md` §12 diagram) | `KPI.3` | `KPI-HEATMAP-VIEW.md` §3; `VIEWPOINTS.md` (h) — 12 goals `GO-01…GO-12` ↔ 21 active business services, 37 derived links; service metric per goal GAP | KPI-GAP-07, KPI-GAP-08 |

### (j.2) Goal → business services matrix (derived: `business_service -[realization]-> capability`, capability `meta.goals`)

| Goal | Name | Serving business services (via capability) |
|---|---|---|
| `GO-01` | GO-01 Auditable decisions (B1) | `BS-02`, `BS-04`, `BS-05`, `BS-06`, `BS-16`, `BS-18`, `BS-19`, `BS-21`, `BS-22` |
| `GO-02` | GO-02 One model, one store; jobs not code paths (B5, B6) | `BS-22` |
| `GO-03` | GO-03 Governed delivery-item completion | `BS-04`, `BS-09` |
| `GO-04` | GO-04 Benefits realised against frozen baselines | `BS-03`, `BS-20`, `BS-21` |
| `GO-05` | GO-05 Self-development under own gates (B3) | `BS-07`, `BS-09` |
| `GO-06` | GO-06 CMMI-5 loop standing (B11) | `BS-07`, `BS-16` |
| `GO-07` | GO-07 Tool estate governed through one broker (B2) | `BS-08` |
| `GO-08` | GO-08 Pull-based marketing and sales on governed runs (B8) | `BS-10`, `BS-12`, `BS-13`, `BS-14`, `BS-15` |
| `GO-09` | GO-09 Strategy-to-completed-work-package outcome chain | `BS-01`, `BS-02`, `BS-03`, `BS-05`, `BS-06`, `BS-18`, `BS-20` |
| `GO-10` | GO-10 Public, reviewable design record (B4) | `BS-15` |
| `GO-11` | GO-11 Tenant-owned model and three surfaces; agent platform MCP-only (B12) | `BS-17` |
| `GO-12` | GO-12 Predictable delivery (B6) | `BS-01`, `BS-17`, `BS-22` |

37 links; all 12 goals and all 21 active services covered; `BS-11` Sales deferred with `C-11` and excluded. No direct `business_service → goal` edge is stated in any source; the view link is the derivation only (no invented edge).

### (j.3) Capability heat-map criteria → required data (articles §4, §5)

| Criterion | Required data | Status in conveyor today |
|---|---|---|
| Cost (articles §4 fill colour) | operational cost of existing systems (run); investment in new IT (change); system → capability allocation; customer-usage allocation factor | GAP — no IT cost per capability in any source (KPI-GAP-03) |
| Strategic importance (articles §4 line width) | company strategic long-term goals; capability → goal relevance weights; weighted-average method | PARTIAL — `GO-01…GO-12` and capability `meta.goals` exist (`00-decisions/02` §3b); five-goal selection and weights GAP (KPI-GAP-04) |
| Maturity (articles §5) | as-is maturity; required (to-be) level; evidence across people, processes, technology, and information | PARTIAL — capability `meta.maturity:{as_is,to_be}` 0–5 (`00-decisions/03` §3.3); `00-decisions/02` §3a as-is→to-be column; four-dimension breakdown GAP (KPI-GAP-05) |
| Efficiency / priority / complexity (articles §5) | assessment data | GAP — criteria named only (KPI-GAP-05) |
| Adaptability (articles §5) | changes in demand, regulation, or customer needs | GAP — approach named only (KPI-GAP-05) |

**Resolution (#3121, 2026-12-21).** The three `P-BA-05` follow-ups are authored as package content in `05-model/KPI-HEATMAP-VIEW.md`: the KPI set under `C-07`/`C-19`/`C-20` (no target invented; every unsourced frequency, method and target is GAP), the capability heat-map criteria with the required data named, and the Goal/Objective/Service view derived from the stated service→capability realization and capability→goal trace. 8 gaps `KPI-GAP-01…KPI-GAP-08` remain; no model, schema, migration or live call is added.

---

## (k) ADM phase coverage content — Phase A/D/E/H (authored #3157, 2026-12-21)

Derived from `05-model/ADM-PHASES.md` and `05-model/ADM-PHASE-ARTEFACTS.json` (#3157; DRAFT package content, not live; prepared items live-pending; model was 143 elements / 217 relationships / 4 views at that pass and is 143/270/4 after the edge passes below). Validated by `05-model/check_adm_phases.py`; scenarios `bash scripts/ci/tests/adm_phase_coverage.sh ADMC.1…ADMC.3`.

### (k.1) Phase D — technology baseline/target and `technology_standards` catalogue

| Part | Count | Gaps |
|---|---:|---|
| Technology baseline (`phase_d.technology_baseline`, Technology-layer kinds) | 18 items | — |
| Technology target (`phase_d.technology_target`, Technology-layer kinds) | 12 items | — |
| `technology_standards` catalogue artefact (`catalog`, phase d, plateau hld) | 20 entries `TS-01…TS-20` | `ADM-D-GAP-04` (live row/approval) |
| `technology_portfolio` catalog artefact (`catalog`, phase d, plateau hld) | 30 entries `TECH-B-01…18`, `TECH-T-01…12` (§1.5) | — |
| `application_technology_matrix` (`matrix`, phase d, plateau hld) | 17 cells `AT-01…AT-17` (§1.6) | — |
| `system_technology_matrix` (`matrix`, phase d, plateau hld) | 13 cells `ST-01…ST-13` (§1.7) | — |
| `CONVEYOR-TECHNOLOGY` model (`docs/architecture/conveyor-technology/`) | 37 elements / 17 relationships / 3 views: `platform_decomposition`, `processing`, `environments_locations` (§1.4) | `ADM-D-GAP-03` closed 2026-12-22 (session 19) |

### (k.2) Phase E — COA-N reconciliation and `gap_analysis` / `candidate_solutions` content

| Prior COA | Canonical id | Status | Gap id | Related canonical (content only) |
|---|---|---|---|---|
| `COA-N1` | — | explicit GAP | `ADM-E-GAP-01` | none (related capability `C-02`) |
| `COA-N2` | — | explicit GAP | `ADM-E-GAP-02` | `COA-02` |
| `COA-N3` | — | explicit GAP | `ADM-E-GAP-03` | `COA-06` |
| `COA-N4` | — | explicit GAP | `ADM-E-GAP-04` | none |
| `COA-N5` | — | explicit GAP | `ADM-E-GAP-05` | `COA-04`, `COA-05`, `COA-06` |
| `COA-N6` | — | explicit GAP | `ADM-E-GAP-06` | none |

6 rows: 0 mapped to a canonical COA, 6 CLOSED dispositions (2026-12-22). `gap_analysis` matrix: 12 entries `G-01…G-12` (each with its package disposition/status). `candidate_solutions` catalogue: 7 entries `COA-01…COA-07` with realizing capabilities/goals recomputed from the model (24 realization edges authored 2026-12-22; `ADM-E-GAP-07` closed). 9 gaps `ADM-E-GAP-01…ADM-E-GAP-09` (E-01…08 closed, E-09 live-pending).

### (k.3) Phase H and Phase A — change triggers/unit, Request for Architecture Work, SoAW, stakeholder_map, requirements_catalog

| Phase | Content | Count | Gaps |
|---|---|---|---|
| H | change triggers | 7 (`CT-01…CT-07`) | — |
| H | change unit `CHG-01`; artefacts `architecture_change_request` / `architecture_requirement` | 1 unit; 2 artefact types (1 + 2 entries) | `ADM-H-GAP-01…ADM-H-GAP-04` |
| H | `request_for_architecture` contract (prepared, live-pending; Lean Canvas authored 2026-12-22: 9 blocks, 7 sourced) | 1 | |
| A | Statement of Architecture Work (prepared, live-pending approval; no approval claimed) | 1 | `ADM-A-GAP-01…ADM-A-GAP-07` |
| A | `stakeholder_map` matrix | 8 entries `SH-01…SH-08` (11 authored `influence` edges to goals, 2026-12-22) | `ADM-A-GAP-02` closed |
| A | `requirements_catalog` | 22 entries (14 RQ typed with `type_basis`, 8 CON typed `constraint`; 8 constraint edges) | `ADM-A-GAP-03`, `ADM-A-GAP-04` closed |

### (k.4) Phase F and Phase G — `implementation_migration_plan` and `compliance_review` content (authored #3157, 2026-12-22)

| Phase | Content | Count | Gaps |
|---|---|---|---|
| F | `implementation_migration_plan` catalogue (`catalog`, phase f, plateau hld; seeded mandatory) | 26 entries: `IMP-00…IMP-04` (`03 §6` phases 0–4), `WAVE-1…WAVE-4` (`UNITS.md` §3), `MIG-01…MIG-08` (measured migrations), `PL-01…PL-09` (plateau roadmap) | `ADM-F-GAP-01/02` closed 2026-12-22; `ADM-F-GAP-03/04` live-pending |
| F | Measured migration ledger at the 2026-12-25 session-31 tree | committed highest `0330_sales_acceptance_invoice_bridge.sql` (325 committed migration files; migrate.rs vector 330, next free 0331); planned 0226 → 0281, 0227 → 0288, 0228 → 0284 | `ADM-F-GAP-02` closed |
| G | `compliance_review` catalogue (`catalog`, phase g, plateau hld; seeded mandatory) | 13 entries `CR-01…CR-13`: six `COMPLIANCE_LEVELS`, review record, waiver, PDCA review calendar (0280/0283), gate refusals, governance baseline, prepared #3185 acts, contract chain | `ADM-G-GAP-01…04` closed 2026-12-22; `ADM-G-GAP-05…07` live-pending |
| G | PT-2 read-only measurement 2026-12-22 (tenant `nonagentic`) | 153 live contracts, 175 reviews, 53 covered, 100 uncovered, 127 projects, 73 without a live contract, 0 waivers, 0 self-reviews; prepared 100-row and 73-project plans unexecuted | `ADM-G-GAP-07` live-pending |

**Resolution (session 20, 2026-12-22) — Phase F and Phase G ADM coverage authored; 11 gap rows added.** The Phase F `implementation_migration_plan` catalogue (26 entries) and the Phase G `compliance_review` catalogue (13 entries) are authored in `05-model/ADM-PHASES.md` §6–§7 and `05-model/ADM-PHASE-ARTEFACTS.json` (`phase_f`, `phase_g`; scenario `ADMC.4`) from the package and repository sources: `03 §6–§7`, `UNITS.md` §3, `docs/plans/architecture/plateau-plan.md` §2–§5, `migrations/README.md` and `crates/store/src/migrate.rs` (measured ledger at HEAD `6b56c67aa7`: highest committed migration `0285_phase_d_technology_artifact_types.sql`), `crates/domain/src/architecture.rs` `COMPLIANCE_LEVELS`, `migrations/0054_architecture.sql`, `migrations/0280_waiver_review_calendar.sql`, `migrations/0283_waiver_review_calendar_tenant_fk.sql`, `docs/plans/architecture/preliminary/governance-baseline.md`, `crates/store/src/architecture.rs`, `crates/actions/src/architecture.rs`, `crates/store/src/snapshot.rs` and the #3185 evidence pack under `docs/evidence/architecture-buildout/phase-g-compliance-coverage/`. Six rows are closed by the authored content (`ADM-F-GAP-01/02`, `ADM-G-GAP-01…04`) and five stay live-pending (`ADM-F-GAP-03/04`, `ADM-G-GAP-05…07`, including G-07's 100 of 153 live contracts without a compliance review); no live artefact row, contract, approval, review, waiver, migration or content_hash is claimed. Validated by `05-model/check_adm_phases.py` (53 gap rows: 42 closed, 11 live-pending; 49 at that session, plus the later Preliminary/Phase C and Phase B additions) and `bash scripts/ci/tests/adm_phase_coverage.sh ADMC.4`.

### (k.5) Preliminary and Phase C — tailored `adm_profile`, terminology register, capability project plan and data views (authored #3157, 2026-12-22)

| Part | Content | Count | Gaps |
|---|---|---|---|
| Preliminary `adm_profile` (§8.1) | live adopted `conveyor-software-delivery` v3 cited from the 2026-12-10 `profile_get` receipt (`01a1f2c1-14c1-74c5-a078-eef117c4f82c`, adopted 2026-11-19, board decision `01a1f2c8-e26f-79ce-a082-5526648a47c5`, phase set preliminary–h, four contract kinds a/f/g/h, artifact_requirements a/b/c/d/preliminary); `adm_profile` schema from migration 0054; per-phase seeded mandatory set comparison (36-row receipt vs 64-row `seed_standard_tx`) | 9 phase rows; no new profile row claimed | `ADM-P-GAP-01` closed; `ADM-P-GAP-06` live-pending |
| Preliminary terminology register (§8.2) | 34 terms `TERM-01…TERM-34` grounded in `GLOSSARY.md`, `SPEC_V2.md` §8.1–§8.2, `governance-baseline.md`, `rcda-practice.md`, `artifact-taxonomy-and-metadata.md` and `03 §3.1`; every row has a definition and a verbatim quote found in its cited source | 34 terms | `ADM-P-GAP-02` closed; `ADM-P-GAP-04` live-pending (no seeded `artifact_type` key) |
| Preliminary capability project plan (§8.3) | five ARCH projects (`ARCH-PRELIM`, `ARCH-PRINCIPLES`, `ARCH-DATA`, `ARCH-MODEL`, `ARCH-BIZ`), 11 milestones `MS-01…MS-11`, 28 work packages `WP-01…WP-28`, 6 roles, 2 capabilities, 6 foundations from `PROGRAMME.md` (2026-12-21 read-only snapshot), `preliminary-phase-assessment.md` and `architecture-roles-and-capabilities.md` | 5 / 11 / 28 | `ADM-P-GAP-03` closed; `ADM-P-GAP-05` live-pending (project-brief outputs 0) |
| Phase C measured state (§9.1) | 2026-12-25 session-31 tree: 419 tables, 13 contexts, 5262 columns, 28 core entities, 1999 glossary terms, 13 tenancy_allowlist (406 force-RLS), 1121 FK relationships on 381 entities, lifecycle 262/146/11, 325 committed migration files ending 0330 (migrate.rs pin 330) | — | `ADM-C-GAP-04` closed |
| Phase C `conceptual_data` (§9.2) | seeded diagram c/hld non-mandatory; 10 entries `CD-01…CD-10` from `data-architecture.md` §3.1–§3.10 (12 of 13 contexts; organisation context absent) | 10 entries | `ADM-C-GAP-01` closed; `ADM-C-GAP-06` live-pending |
| Phase C `logical_data` (§9.3) | seeded diagram c/hld non-mandatory; 12 entries `LD-01…LD-12` from `data-architecture.md` §4.1–§4.4, §5–§12 | 12 entries | `ADM-C-GAP-02` closed |
| Phase C `data_dissemination` (§9.4) | seeded diagram c/hld non-mandatory; 10 entries `DD-01…DD-10`: 7 external stores from `data-entities.json` `external_stores` and 3 rules from `data-architecture-review.md` §3.2, §3.3, §3.8 | 10 entries | `ADM-C-GAP-03` closed |
| Phase C live rows and review findings | no live artefact row/approval claimed for the three diagram types; mandatory `data_entity_catalog` live row and open `DA-R01…DA-R10` findings unclaimed | — | `ADM-C-GAP-05`, `ADM-C-GAP-07` live-pending |

**Resolution (2026-12-22) — Preliminary and Phase C ADM coverage authored; 14 gap rows added.** The tailored `adm_profile` content, 34-term terminology register and architecture capability project plan are authored in `05-model/ADM-PHASES.md` §8 and `05-model/ADM-PHASE-ARTEFACTS.json` (`phase_preliminary`; scenario `ADMC.5`); the Phase C `conceptual_data`, `logical_data` and `data_dissemination` views and the committed-HEAD measured state are authored in §9 and `phase_c` (scenario `ADMC.5`). Sources: `docs/evidence/t9-live/architecture-reads-20261210T194140Z.json` (`profile_get`), `migrations/0054_architecture.sql`, `crates/store/src/architecture.rs` `seed_standard_tx`, `docs/plans/architecture/preliminary/*.md`, `docs/plans/architecture/architecture-roles-and-capabilities.md`, `docs/plans/architecture-buildout/PROGRAMME.md`, `docs/design/architecture/data-architecture.md`, `docs/design/architecture/data-entities.json` (committed HEAD `6b56c67aa7`), `docs/plans/architecture/data-architecture-review.md` and `crates/store/src/migrate.rs`. Seven Preliminary gaps (`ADM-P-GAP-01…03` closed 2026-12-22; `ADM-P-GAP-04…07` live-pending) and seven Phase C gaps (`ADM-C-GAP-01…04` closed 2026-12-22; `ADM-C-GAP-05…07` live-pending) bring the register to 49 rows at that session (53 rows after the later Preliminary/Phase C and Phase B additions: 42 closed, 11 live-pending). Validated by `05-model/check_adm_phases.py` and `bash scripts/ci/tests/adm_phase_coverage.sh ADMC.5`.

**Resolution (session 30, 2026-12-25) — live acts executed; gap register 42 closed / 11 open.** The session-30 live-act evidence pack
`docs/evidence/architecture-buildout/session-30-live-acts-2026-12-25/` records: the Statement of
Architecture Work and the Request for Architecture Work live v2; 31 architecture artefact rows
approved; the PROGRAMME model published (`content_hash`
`2bceed08d38296c53c455c6c8a67d997298763c6a242e79996098fc2e73f4308`) and the CONVEYOR-TECHNOLOGY
model published (`content_hash`
`f2eb045224e4599e543c808445c9c84f9bea9f7590d5b8b05f52f51c18883031`); the CONVEYOR-STRATEGY model
validated but its publish refused 422 (329,083 bytes over the 262,144-byte cap, since raised
locally to 512 KiB). Nine gaps close live-executed 2026-12-25 (`ADM-A-GAP-01`, `ADM-A-GAP-06`,
`ADM-C-GAP-05`, `ADM-D-GAP-04`, `ADM-E-GAP-09`, `ADM-H-GAP-04`, `ADM-P-GAP-04`, `ADM-P-GAP-05`,
`ADM-P-GAP-07`); the 11 still-open rows are `ADM-B-GAP-02`, `ADM-B-GAP-04`, `ADM-C-GAP-07`,
`ADM-F-GAP-03`, `ADM-F-GAP-04`, `ADM-G-GAP-05`, `ADM-G-GAP-06`, `ADM-G-GAP-07`, `ADM-H-GAP-01`,
`ADM-H-GAP-02` and `ADM-P-GAP-06` (`ADM-PHASES.md` §5).
