# Decision Register — canonical owner decisions (register IDs `R-01…R-17`)

**Package:** `docs/conveyor-strategy-architecture-2026-12-19/` · **Issue:** #3100 · **Status: ALL 17 DECISIONS SIGNED BY THE OWNER — decision date and adoption date 2026-12-19.**

**About the ID.** `R-01…R-17` is a **new register ID** assigned by this consolidated file. It is **not an owner numbering**; it replaces nothing in the source documents and is not an `O-*`, `D-*` or SPEC `D#` id. The legacy crosswalk column keeps every original reference (`O-*`, `D-*`, audit item, `P`/`C`/`D` source shorthand, `06 §3` row).

**About the rows.** The 17 rows are the decisions exactly as listed in `00-decisions/06-final-review-readiness.md` §3 ("Owner decisions blocking units"), one row each, in the same order; decision text, recommendation, blocks and source are taken from that table and the cited decision sections. Nothing here is a new decision. Recommendations are the documents' own recommendations, one line each; the owner decided them.

**Date columns.** Signed by the owner in the decision interview on 2026-12-19. `Decision date` = `2026-12-19` and `Adoption date` = `2026-12-19` for every row; the owner's recorded outcome for each row (including deviations from the recommendation) is in §1a.

## 1. The 17 canonical owner decisions

| Register ID | Decision (one sentence) | Recommendation (one line) | Status | Blocks (canonical units) | Legacy crosswalk | Source § |
|---|---|---|---|---|---|---|
| **R-01** | Adopt PF-1 v5 — `AP-01…AP-20` text/IDs in a fresh namespace, its decision row and adoption date — as the one governed `principles_catalog`, superseding v4, with `SPEC_V2 §3` as a checked projection. | Adopt PF-1 v5 `AP-01…AP-20` in the `AP-##` namespace; governed artefact + snapshot + checked SPEC projection. | signed 2026-12-19 | P-U1, P-U2, P-U3 | `06 §3` row 1; P §6; D-1; audit 1; R1 | `01 §1`, `§2a`, `§6`; `03 §8` D-1; `06 §3` row 1 |
| **R-02** | Decide whether `DP-1…DP-13` fold into v5 now or stay a crosswalked domain extension. | Keep `DP-1…DP-13` as a crosswalked subordinate domain extension citing parent AP; do not fold into v5. | signed 2026-12-19 | P-U1, P-U2 | `06 §3` row 2; P §6; D-1; audit 2 | `01 §3`, `§4a`; `03 §8` D-1; `06 §3` row 2 |
| **R-03** | Grant a waiver for live compliance reviews still citing old `P#` IDs. | Delivery-only follow-up: waiver naming owner, reason, cost/risk and review date. | signed 2026-12-19 | P-U3 (compliance scenario) | `06 §3` row 3; P §6; audit 3 | `01 §3`, `§6`; `06 §3` row 3 |
| **R-04** | Adopt the capability catalogue `C-01…C-22` (22 defined, 21 active seeded, `C-11` DEFERRED), the 7 L1 default domains and "one definition, two usages", with adoption date. | Adopt `C-01…C-22`, 7 seeded per-tenant default domains, one `capability` definition/two usages; sign-off of already-decided substance + adoption date. | signed 2026-12-19 | C-U0, C-U1, C-U3, C-U6 | `06 §3` row 4; C O-1…O-4; D-2; audit 4; R2 | `02 §1`, `§3`, `§7`; `03 §8` D-2; `06 §3` row 4 |
| **R-05** | Keep the SAFe `value_stream` row and the ArchiMate `value_stream` element as two linked concepts; stages and `course_of_action` are model-only. | Yes — keep both linked by `trace_link`; stages are `value_stream` elements with `meta.key='st-xx'`; COA model-only (O-10 ratifies). | signed 2026-12-19 | C-U2, C-U1, C-U6 | `06 §3` row 5; C O-5; audit 5; R7 | `02 §3d`, `§7` O-5; `06 §3` row 5 |
| **R-06** | Make the capability catalogue the planning/reporting unit; keep the 17 capability-envelope projects as delivery work packages; add `capabilities.portfolio` and Board `subject_kind='model'`. | Yes — catalogue is the planning/reporting unit; 17 envelope projects (all 75 projects) stay delivery work packages linked by `trace_link`; add the new read and Board model subject. | signed 2026-12-19 | C-U3, C-U1, C-U6 | `06 §3` row 6; C O-6; D-5; audit 6; R8 | `02 §4B`, `§7` O-6; `03 §8` D-5; `06 §3` row 6 |
| **R-07** | Adopt `0226` scope anchors (tenant-composite FKs), strict `campaign.create` (requires a published COA element from C-U9) and conveyor as campaign/lead system of record, recording the "approved strategy set" rule from prior report decision 4. | Yes — `0226` tenant-composite anchors, strict `campaign.create`, conveyor SoR; record the approved-strategy-set rule. | signed 2026-12-19 | C-U4, C-U5, C-U8 | `06 §3` row 7; C O-7; D-5; audit 7; R dec 3–6 | `02 §5`, `§7` O-7; `03 §4.1`, `§8` D-5; `06 §3` row 7 |
| **R-08** | Approve the NEW `strategy-architect` skill and the updated role/skill table entries (rule files owner-applied). | Yes — approve the new skill and owner-applied role/skill rows. | signed 2026-12-19 | C-U7 | `06 §3` row 8; C O-8; audit 8 | `02 §7` O-8; `06 §3` row 8 |
| **R-09** | Record the AP-03 + AP-12 catalogue seed bootstrap: the changed create-only importer writes the 21 active rows as a direct store write, without `capabilities.publish`. | (i) Seed rows as `draft` and publish each tenant via `capabilities.publish`; (ii) owner-approved bootstrap exception tied to the `seed/capability-catalogue.json` file hash only where no second approver exists. | signed 2026-12-19 | C-U1 | `06 §3` row 9; C O-9; D-9; P §6(a); audit 14a | `01 §6(a)`; `02 §7` O-9; `03 §8` D-9; `06 §3` row 9 |
| **R-10** | Ratify O-5 and pick the canonical citation rule for the disclosed AP-11 dual representations: capability row↔element, SAFe `value_stream` row↔element, and `capability.meta.principles` vs influence edges. | Ratify O-5; row authoritative + one-to-one `trace_link`; `capability.meta.principles` canonical for row citations, influence edges canonical for the graph (documented redundancy). | signed 2026-12-19 | C-U1, C-U6, C-U4 (links) | `06 §3` row 10; C O-10; D-10; P §6(b); audit item 14 | `01 §6(b)`; `02 §7` O-10; `03 §8` D-10; `06 §3` row 10 |
| **R-11** | Decide AP-09 for `C-11`: exclude `C-11` from the active seed until M3 opens, or ratify an exception. | Exclude `C-11` from the active seed until M3 opens (active seed = 21: `C-01…C-10`, `C-12…C-22`; catalogue defines 22 with `C-11` DEFERRED); owner may override. | signed 2026-12-19 | C-U1 | `06 §3` row 11; C O-11; D-11; P §6(c) | `01 §6(c)`; `02 §7` O-11; `03 §8` D-11; `06 §3` row 11 |
| **R-12** | Decide AP-04 instrument/noise band for new procedures `benefits.trace`, `capabilities.portfolio` and the 21-active catalogue seed import. | Frozen fixture set + version pin as the instrument, noise band N/A for deterministic reads/seeds; defer adoption if statistical measurement is required. | signed 2026-12-19 | C-U1, C-U5, C-U6 | `06 §3` row 12; C O-12; D-12; P §6(d) | `01 §6(d)`; `02 §7` O-12; `03 §8` D-12; `06 §3` row 12 |
| **R-13** | Decide whether `0227` deletes the nine legacy domain rows in-migration or hides them. | Delete after remap only when no capability references them (not hide); tenant custom domain codes untouched; prior release re-ensures lazily. | signed 2026-12-19 | C-U1 | `06 §3` row 13; D-3; audit 9 | `02 §7` O-2; `03 §4.2`, `§8` D-3; `06 §3` row 13 |
| **R-14** | Confirm the per-tenant catalogue seed create-only import for every active tenant. | Yes — create-only per-tenant seed of the 21 active rows for every active tenant; 7 domains are platform defaults, tenant-editable. | signed 2026-12-19 | C-U1 | `06 §3` row 14; D-4; C O-3; audit 10 | `02 §7` O-3; `03 §5`, `§8` D-4; `06 §3` row 14 |
| **R-15** | Decide `0228` timing (≥1 release after the seed is live) and keeping `capability.code` tenant-unique. | Yes — drop `business_capability` only after ≥1 release in which no code reads it; keep `capability_tenant_code_key` tenant-unique. | signed 2026-12-19 | DU4 | `06 §3` row 15; D-6; audit 11 | `03 §4.3`, `§8` D-6; `06 §3` row 15 |
| **R-16** | Confirm `scripts/build-programme-seed.py` stays retired and `coverage.json` stays a gitignored build product. | Yes — retired by design; re-point evidence; `coverage.json` checked by `scripts/build-coverage.py --check`. | signed 2026-12-19 | P-U3 | `06 §3` row 16; D-7; audit 12 | `03 §8` D-7, `§9` item 7; `01 §2b` AP-16; `06 §3` row 16 |
| **R-17** | Adopt D-8: no `architecture_artifact_entry` trace end and no trace meta column; AP citations use `capability.meta.principles` + element `meta.pf1_entry_uid`. | Yes now — no entry end or trace meta column; add an end only if a reader names it. | signed 2026-12-19 | P-U2, C-U2, C-U6 | `06 §3` row 17; D-8; P §3 (:141-143); audit 13 | `01 §3`; `03 §3.2`, `§8` D-8; `06 §3` row 17 |

## 1a. Owner outcomes recorded 2026-12-19 (decision interview)

The owner's recorded answer for each register row. “As recommended” rows confirm the recommendation
unchanged; **deviation** / **direction** rows record a different disposition or an architecture
direction given by the owner and govern the follow-up units.

| Register ID | Owner decision (2026-12-19) | Relation to recommendation |
|---|---|---|
| **R-01** | Adopt PF-1 v5 `AP-01…AP-20` in `AP-##`; supersede v4; `SPEC_V2 §3` as checked projection. | As recommended. |
| **R-02** | Fold `DP-1…DP-13` into v5 now. | **Deviation** — recommendation was a crosswalked subordinate extension. |
| **R-03** | No waiver: commitment to refactor based on written reports, which become GitHub issues. | **Deviation** — recommendation was a delivery-only waiver naming owner, reason, cost/risk and review date. |
| **R-04** | Adopt the full catalogue after analysis, with a GitHub issue to adopt fully. | Qualification of the recommendation — adoption proceeds with a dedicated GitHub issue; `C-11` still excluded until M3 (R-11). |
| **R-05** | The SAFe value stream is the value stream inside a project; the ArchiMate value stream is the value stream related to a Business Model Canvas / related to an enterprise (domain). The two are distinct concepts, not a one-to-one duplicate. | **Clarification/deviation** — recommendation was two linked concepts by `trace_link`. |
| **R-06** | The architecture capability uses TOGAF capability-based planning (assessment / roadmapping / plateaus); MSP/SAFe are the framework for TOGAF ADM Phase F and G and are multi-disciplinary (customer, product-owner, PM, developer, tester, analyst, architect roles). The process is Strategy (BMC/GTM etc.) + strategic architecture → TOGAF ADM phases A–E → project start request → MSP programme with SAFe projects. Architecture decides the enterprise capabilities. | **Direction** — recorded as the governing operating model for the capability catalogue and the follow-up units. |
| **R-07** | Adopt all: `0226` anchors, strict `campaign.create`, conveyor as campaign/lead SoR, approved-strategy-set rule. | As recommended. |
| **R-08** | Approve the `strategy-architect` skill and the role/skill table entries (rule files owner-applied). | As recommended. |
| **R-09** | Seed rows as draft and publish each tenant via `capabilities.publish`; hash-bound bootstrap exception (AP-03 + AP-12) only where no second approver exists. | As recommended. Superseded in part by R-14 (no per-tenant seed import). |
| **R-10** | Rows authoritative; capability row ↔ ArchiMate capability element one-to-one `trace_link`; `capability.meta.principles` canonical for row citations, influence edges canonical for the graph; SAFe and ArchiMate value streams stay separate concepts (R-05). | As recommended with the R-05 clarification. |
| **R-11** | Exclude `C-11` until M3 opens (active seed = 21: `C-01…C-10`, `C-12…C-22`). | As recommended. |
| **R-12** | Seed imports rejected — “the architecture is in the database! same as safe and roles and capabilities and processes and procedures! i do not care for ‘seed import’”. For `benefits.trace` and `capabilities.portfolio` the AP-04 instrument is a frozen fixture set + version pin, noise band N/A (no seed import). | **Deviation** — the seed-import part of the recommendation is rejected; AP-04 instrument recorded for the two procedures. |
| **R-13** | Delete the nine legacy domain rows in `0227` after remap (no hide; tenant custom codes untouched). | As recommended. |
| **R-14** | No seed import — the database is the truth (per-tenant seed import dropped). | **Deviation** — recommendation was create-only per-tenant seed of the 21 active rows. |
| **R-15** | Drop and refactor. Future concern: look at the Bevy game spec for line management (continuous) beside the architecture/portfolio/programme/project change machine (non-continuous); strategic architecture + BMC/operating model/capability analysis as strategic and tactical levels of the continuous organisation (minimal effect now). | **Direction** — drop `business_capability` and refactor; future continuity note recorded. |
| **R-16** | Yes — retired; if retired, archive the script and stop running scripts on retired artifacts. | As recommended, with the archive instruction. |
| **R-17** | Add the trace meta column; `architecture_artifact_entry` trace end still not added. | **Deviation** — recommendation was D-8 (no trace meta column). |

## 2. Non-blocking prior decisions (answered / deferred — not blocking)

These two prior-report decisions (`01-prior/01` §10, report decision numbers 9 and 10) are recorded by `06 §3` as **not blocking**. They are not part of the 17-row sign-off set and have no register unit `blocks`.

| Legacy ID | Decision | Disposition | Blocks | Source |
|---|---|---|---|---|
| Report decision 9 (profile legality) | Keep the profile permissive (same-layer structural rule only) and `constraint`/`meaning`/`value`/junctions/`plateau` deferred; do not invest in the full 30×11 validity matrix. | **answered/deferred — not blocking** (recommended: keep permissive; `06 §3` note). Owner decision 2026-12-19 (Table B #7): **extend the profile with the `plateau` kind** and transition/Implementation & Migration elements; the rest of the permissive stance stood. Superseded by the owner decision 2026-12-22: all 61 ArchiMate 3.2 element kinds and the registry relationship-legality matrix are adopted (`ARCHITECTURE-VISION.md` §/8.6, `05-model/README.md`). | none | `01-prior/01 §10` item 9; `06 §3` note; `04 §6`; `03-sources/06-framework-application.md` Table B #7 |
| Report decision 10 (content provenance) | Defer whether `site.plan`, `blog.start`, `produce.brief` accept `campaign_id`; card→campaign metadata is enough for now. | **answered/deferred — not blocking** (recommended: defer; revisit later) | none | `01-prior/01 §10` item 10; `06 §3` note |

## 2a. Business architecture positions (owner-decided 2026-12-19)

These eight positions were PROPOSED in the Phase B draft and were decided by the owner on 2026-12-19. Decision date and adoption date are 2026-12-19. The model stays an offline draft (no live publish/hash) until the follow-up units land (C-U9/C-U6 extension, DB-created `artifact_type` rows).

| ID | Position | Recommendation | Owner decision (2026-12-19) | Status | Source |
|---|---|---|---|---|---|
| P-BA-01 | Adopt the Business layer in the programme architecture | Adopt; keep draft as input until signed | Adopt the Business layer; extend the scopes of C-U9 and C-U6 with Business-layer elements | DECIDED 2026-12-19 | `BUSINESS-ARCHITECTURE.md` §13; `03-sources/06-framework-application.md` Table B #10 |
| P-BA-02 | Adopt business-service catalogue `BS-01…BS-22` (21 active; `BS-11` deferred with C-11); new BS-18…BS-22 | Adopt active 21; keep BS-11 deferred | Adopt BS-01…BS-22, 21 active, `BS-11` deferred with `C-11`; BS-18…BS-22 included | DECIDED 2026-12-19 | `BUSINESS-ARCHITECTURE.md` §6 |
| P-BA-03 | Adopt actor/role/function/process/object catalogues (`BA`, `BR`, `BF`, `BP`, `BO`) | Adopt baseline; confirm owner-seat names | Adopt all five catalogues as baseline; owner-seat names confirmed | DECIDED 2026-12-19 | `BUSINESS-ARCHITECTURE.md` §3, §7–§9 |
| P-BA-04 | Adopt the RACI accountability matrix and capability × value-stream stage matrix | Adopt sourced cells; leave unknown cells GAP | Adopt both matrices and assign the seats now: derive and create new roles and RACI as part of the business architecture of the conveyor development programme (fill R/C/I cells and C-18…C-22 accountable seats) | DECIDED 2026-12-19 | `BUSINESS-ARCHITECTURE.md` §3.3, §5 |
| P-BA-05 | KPI/measure set, capability heat-map criteria, Goal/Objective/Service view | Follow-up; no invented targets | Adopt all three as follow-up under C-07/C-19/C-20; no invented targets | DECIDED 2026-12-19 | Table B #8/#9; §10 |
| P-BA-06 | Board charter, compliance categories/waiver cycle, contract chain | Follow-up under C-19/C-02; do not invent charter text | Adopt all in C-19/C-02/C-U3: Board charter, Design Board, six compliance categories + waiver/PDCA cycle, full contract chain | DECIDED 2026-12-19 | Table B #4/#5 |
| P-BA-07 | RCDA solution-architecture decision cycle and runway | Adopt under C-02/C-19 or declare out of scope | Adopt RCDA under C-02/C-19 (decision cycle + architecture runway); name the unit and procedure map | DECIDED 2026-12-19 | Table B #1 |
| P-BA-08 | Publication route for the Business-layer model, binding ownership, missing Phase B `artifact_type` rows | Keep separate Phase B draft with one binding (`business_capability_map`); extend standard/seed; reconcile at C-U9/C-U6 after sign-off | Keep the separate Phase B draft; create the 3 missing `artifact_type` rows (`business_footprint`, `functional_decomposition`, `value_stream_stages`) via DB/migration, not a seed file; bind the 4 other views; no live publish/hash until C-U9/C-U6 | DECIDED 2026-12-19 | `BUSINESS-ARCHITECTURE.md` §13–§14; `crates/store/src/architecture.rs` |

## 2b. Framework and carried-gap decisions recorded 2026-12-19

Decision date and adoption date are 2026-12-19 for every row. Detail and sources are in `03-sources/06-framework-application.md` (Table B/C) and `BUSINESS-ARCHITECTURE.md` §13–§14.

| Item | Owner decision (2026-12-19) | Status |
|---|---|---|
| Table B #2 — 9-dimension architecture maturity model | Adopt under Preliminary; deconflict with AS-06 | DECIDED 2026-12-19 |
| Table B #3 — 7-category Architecture Skills Framework | Adopt under Preliminary (assessment, maturity mapping, role development paths) | DECIDED 2026-12-19 |
| Table B #6 — TOGAF artifact taxonomy and metadata standard | Adopt taxonomy + metadata: full chart as required artefact inventory and metadata standard mandatory in C-02/C-U3 | DECIDED 2026-12-19 |
| Table B #7 — Plateau, roadmap, transition scenarios | Extend the profile with the `plateau` kind and transition/Implementation & Migration elements; model plateaus in ArchiMate | DECIDED 2026-12-19 |
| Table C — Business Model Canvas, three-horizon planning, SWOT/Balanced Scorecard, strategic-workshop sequence, Enterprise Continuum + industry templates | All adopted | DECIDED 2026-12-19 |
| GAP-06 — OUT catalogue missing | Author the full OUT catalogue from sources now before C-U9 publishes; four labels confirmed; undefined ids stay explicit GAP | DECIDED 2026-12-19 |
| GAP-08 — `OUT-04` conflict (`GO-01` vs `GO-04`) | Keep both edges: `OUT-04 → GO-01` and `OUT-04 → GO-04` | DECIDED 2026-12-19 |
| GAP-01…05, 09…11 — disconnected element families | Source-grounded follow-up pass (author edges only from stated sources; no invented edges; rest stays GAP) | DECIDED 2026-12-19 |
| Carried source conflicts (C-10 campaign/lead, W1, `ops.host_*`) | The new architecture reshapes parts of the already-implemented programme and surfaces implementation issues to be resolved in the programme; architecture governance becomes part of the governance & compliance capability developed yesterday, alongside risk management | DIRECTION 2026-12-19 |

## 3. Sign-off record

Recorded from the owner's decision interview on 2026-12-19. Authority: the Architecture Board approves the artefact under `SPEC_V2 §8.1`; the owner signs the decision record and adoption date. The session records the owner's answers; Architecture Board approval of the artefact remains under C-19 / `SPEC_V2 §8.1` and no Board approval row is claimed here. The source files in `00-decisions/` (including review records `04`–`06`) are historical snapshots authored before this sign-off and keep their pre-sign-off "owner sign-off pending" wording; they are not rewritten here.

| Register ID | Signed by (owner / Architecture Board) | Decision date | Adoption date |
|---|---|---|---|
| R-01 | Owner | 2026-12-19 | 2026-12-19 |
| R-02 | Owner | 2026-12-19 | 2026-12-19 |
| R-03 | Owner | 2026-12-19 | 2026-12-19 |
| R-04 | Owner | 2026-12-19 | 2026-12-19 |
| R-05 | Owner | 2026-12-19 | 2026-12-19 |
| R-06 | Owner | 2026-12-19 | 2026-12-19 |
| R-07 | Owner | 2026-12-19 | 2026-12-19 |
| R-08 | Owner | 2026-12-19 | 2026-12-19 |
| R-09 | Owner | 2026-12-19 | 2026-12-19 |
| R-10 | Owner | 2026-12-19 | 2026-12-19 |
| R-11 | Owner | 2026-12-19 | 2026-12-19 |
| R-12 | Owner | 2026-12-19 | 2026-12-19 |
| R-13 | Owner | 2026-12-19 | 2026-12-19 |
| R-14 | Owner | 2026-12-19 | 2026-12-19 |
| R-15 | Owner | 2026-12-19 | 2026-12-19 |
| R-16 | Owner | 2026-12-19 | 2026-12-19 |
| R-17 | Owner | 2026-12-19 | 2026-12-19 |

**Notes on the legacy IDs.** `O-1…O-12` are defined in `02 §7`; `D-1…D-12` in `03 §8`; `D-01…D-08` in `01-prior/01` are prior-report drift findings (a different family), and `D1–D87` are `SPEC_V2` decision ids (see `GLOSSARY.md`). Legacy `O-3` is referenced by two 06 §3 rows (R-04 and R-14); `D-1` is referenced by R-01 and R-02; `D-5` by R-06 and R-07 — the register keeps one row per canonical decision and preserves the original citation in the crosswalk column (`04 §7`; `06 §3`). The audit §7 list has 13 items; item 14 (AP-03/AP-11/AP-09/AP-04 owner rows) was added in `04 §8` (`06 §3` cites "audit 14a").
