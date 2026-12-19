# Decision Register — canonical owner decisions (register IDs `R-01…R-17`)

**Package:** `docs/conveyor-strategy-architecture-2026-12-19/` · **Issue:** #3100 · **Status: ALL 17 DECISIONS ARE "OWNER SIGN-OFF PENDING" — 0 signed.**

**About the ID.** `R-01…R-17` is a **new register ID** assigned by this consolidated file. It is **not an owner numbering**; it replaces nothing in the source documents and is not an `O-*`, `D-*` or SPEC `D#` id. The legacy crosswalk column keeps every original reference (`O-*`, `D-*`, audit item, `P`/`C`/`D` source shorthand, `06 §3` row).

**About the rows.** The 17 rows are the decisions exactly as listed in `00-decisions/06-final-review-readiness.md` §3 ("Owner decisions blocking units"), one row each, in the same order; decision text, recommendation, blocks and source are taken from that table and the cited decision sections. Nothing here is a new decision. Recommendations are the documents' own recommendations, one line each; the owner decides. (`00-decisions/01–03` headers say each recommendation was prepared "acting on the owner's delegated decision"; formal Board/owner sign-off of the text, decision row and adoption date remains with the owner — `01 §3`.)

**Date columns.** All `Decision date` and `Adoption date` fields are `—`: no date has been signed or adopted, and none is invented here.

## 1. The 17 canonical owner decisions

| Register ID | Decision (one sentence) | Recommendation (one line) | Status | Blocks (canonical units) | Legacy crosswalk | Source § |
|---|---|---|---|---|---|---|
| **R-01** | Adopt PF-1 v5 — `AP-01…AP-20` text/IDs in a fresh namespace, its decision row and adoption date — as the one governed `principles_catalog`, superseding v4, with `SPEC_V2 §3` as a checked projection. | Adopt PF-1 v5 `AP-01…AP-20` in the `AP-##` namespace; governed artefact + snapshot + checked SPEC projection. | owner sign-off pending | P-U1, P-U2, P-U3 | `06 §3` row 1; P §6; D-1; audit 1; R1 | `01 §1`, `§2a`, `§6`; `03 §8` D-1; `06 §3` row 1 |
| **R-02** | Decide whether `DP-1…DP-13` fold into v5 now or stay a crosswalked domain extension. | Keep `DP-1…DP-13` as a crosswalked subordinate domain extension citing parent AP; do not fold into v5. | owner sign-off pending | P-U1, P-U2 | `06 §3` row 2; P §6; D-1; audit 2 | `01 §3`, `§4a`; `03 §8` D-1; `06 §3` row 2 |
| **R-03** | Grant a waiver for live compliance reviews still citing old `P#` IDs. | Delivery-only follow-up: waiver naming owner, reason, cost/risk and review date. | owner sign-off pending | P-U3 (compliance scenario) | `06 §3` row 3; P §6; audit 3 | `01 §3`, `§6`; `06 §3` row 3 |
| **R-04** | Adopt the capability catalogue `C-01…C-22` (22 defined, 21 active seeded, `C-11` DEFERRED), the 7 L1 default domains and "one definition, two usages", with adoption date. | Adopt `C-01…C-22`, 7 seeded per-tenant default domains, one `capability` definition/two usages; sign-off of already-decided substance + adoption date. | owner sign-off pending | C-U0, C-U1, C-U3, C-U6 | `06 §3` row 4; C O-1…O-4; D-2; audit 4; R2 | `02 §1`, `§3`, `§7`; `03 §8` D-2; `06 §3` row 4 |
| **R-05** | Keep the SAFe `value_stream` row and the ArchiMate `value_stream` element as two linked concepts; stages and `course_of_action` are model-only. | Yes — keep both linked by `trace_link`; stages are `value_stream` elements with `meta.key='st-xx'`; COA model-only (O-10 ratifies). | owner sign-off pending | C-U2, C-U1, C-U6 | `06 §3` row 5; C O-5; audit 5; R7 | `02 §3d`, `§7` O-5; `06 §3` row 5 |
| **R-06** | Make the capability catalogue the planning/reporting unit; keep the 17 capability-envelope projects as delivery work packages; add `capabilities.portfolio` and Board `subject_kind='model'`. | Yes — catalogue is the planning/reporting unit; 17 envelope projects (all 75 projects) stay delivery work packages linked by `trace_link`; add the new read and Board model subject. | owner sign-off pending | C-U3, C-U1, C-U6 | `06 §3` row 6; C O-6; D-5; audit 6; R8 | `02 §4B`, `§7` O-6; `03 §8` D-5; `06 §3` row 6 |
| **R-07** | Adopt `0226` scope anchors (tenant-composite FKs), strict `campaign.create` (requires a published COA element from C-U9) and conveyor as campaign/lead system of record, recording the "approved strategy set" rule from prior report decision 4. | Yes — `0226` tenant-composite anchors, strict `campaign.create`, conveyor SoR; record the approved-strategy-set rule. | owner sign-off pending | C-U4, C-U5, C-U8 | `06 §3` row 7; C O-7; D-5; audit 7; R dec 3–6 | `02 §5`, `§7` O-7; `03 §4.1`, `§8` D-5; `06 §3` row 7 |
| **R-08** | Approve the NEW `strategy-architect` skill and the updated role/skill table entries (rule files owner-applied). | Yes — approve the new skill and owner-applied role/skill rows. | owner sign-off pending | C-U7 | `06 §3` row 8; C O-8; audit 8 | `02 §7` O-8; `06 §3` row 8 |
| **R-09** | Record the AP-03 + AP-12 catalogue seed bootstrap: the changed create-only importer writes the 21 active rows as a direct store write, without `capabilities.publish`. | (i) Seed rows as `draft` and publish each tenant via `capabilities.publish`; (ii) owner-approved bootstrap exception tied to the `seed/capability-catalogue.json` file hash only where no second approver exists. | owner sign-off pending | C-U1 | `06 §3` row 9; C O-9; D-9; P §6(a); audit 14a | `01 §6(a)`; `02 §7` O-9; `03 §8` D-9; `06 §3` row 9 |
| **R-10** | Ratify O-5 and pick the canonical citation rule for the disclosed AP-11 dual representations: capability row↔element, SAFe `value_stream` row↔element, and `capability.meta.principles` vs influence edges. | Ratify O-5; row authoritative + one-to-one `trace_link`; `capability.meta.principles` canonical for row citations, influence edges canonical for the graph (documented redundancy). | owner sign-off pending | C-U1, C-U6, C-U4 (links) | `06 §3` row 10; C O-10; D-10; P §6(b); audit item 14 | `01 §6(b)`; `02 §7` O-10; `03 §8` D-10; `06 §3` row 10 |
| **R-11** | Decide AP-09 for `C-11`: exclude `C-11` from the active seed until M3 opens, or ratify an exception. | Exclude `C-11` from the active seed until M3 opens (active seed = 21: `C-01…C-10`, `C-12…C-22`; catalogue defines 22 with `C-11` DEFERRED); owner may override. | owner sign-off pending | C-U1 | `06 §3` row 11; C O-11; D-11; P §6(c) | `01 §6(c)`; `02 §7` O-11; `03 §8` D-11; `06 §3` row 11 |
| **R-12** | Decide AP-04 instrument/noise band for new procedures `benefits.trace`, `capabilities.portfolio` and the 21-active catalogue seed import. | Frozen fixture set + version pin as the instrument, noise band N/A for deterministic reads/seeds; defer adoption if statistical measurement is required. | owner sign-off pending | C-U1, C-U5, C-U6 | `06 §3` row 12; C O-12; D-12; P §6(d) | `01 §6(d)`; `02 §7` O-12; `03 §8` D-12; `06 §3` row 12 |
| **R-13** | Decide whether `0227` deletes the nine legacy domain rows in-migration or hides them. | Delete after remap only when no capability references them (not hide); tenant custom domain codes untouched; prior release re-ensures lazily. | owner sign-off pending | C-U1 | `06 §3` row 13; D-3; audit 9 | `02 §7` O-2; `03 §4.2`, `§8` D-3; `06 §3` row 13 |
| **R-14** | Confirm the per-tenant catalogue seed create-only import for every active tenant. | Yes — create-only per-tenant seed of the 21 active rows for every active tenant; 7 domains are platform defaults, tenant-editable. | owner sign-off pending | C-U1 | `06 §3` row 14; D-4; C O-3; audit 10 | `02 §7` O-3; `03 §5`, `§8` D-4; `06 §3` row 14 |
| **R-15** | Decide `0228` timing (≥1 release after the seed is live) and keeping `capability.code` tenant-unique. | Yes — drop `business_capability` only after ≥1 release in which no code reads it; keep `capability_tenant_code_key` tenant-unique. | owner sign-off pending | DU4 | `06 §3` row 15; D-6; audit 11 | `03 §4.3`, `§8` D-6; `06 §3` row 15 |
| **R-16** | Confirm `scripts/build-programme-seed.py` stays retired and `coverage.json` stays a gitignored build product. | Yes — retired by design; re-point evidence; `coverage.json` checked by `scripts/build-coverage.py --check`. | owner sign-off pending | P-U3 | `06 §3` row 16; D-7; audit 12 | `03 §8` D-7, `§9` item 7; `01 §2b` AP-16; `06 §3` row 16 |
| **R-17** | Adopt D-8: no `architecture_artifact_entry` trace end and no trace meta column; AP citations use `capability.meta.principles` + element `meta.pf1_entry_uid`. | Yes now — no entry end or trace meta column; add an end only if a reader names it. | owner sign-off pending | P-U2, C-U2, C-U6 | `06 §3` row 17; D-8; P §3 (:141-143); audit 13 | `01 §3`; `03 §3.2`, `§8` D-8; `06 §3` row 17 |

## 2. Non-blocking prior decisions (answered / deferred — not blocking)

These two prior-report decisions (`01-prior/01` §10, report decision numbers 9 and 10) are recorded by `06 §3` as **not blocking**. They are not part of the 17-row sign-off set and have no register unit `blocks`.

| Legacy ID | Decision | Disposition | Blocks | Source |
|---|---|---|---|---|
| Report decision 9 (profile legality) | Keep the profile permissive (same-layer structural rule only) and `constraint`/`meaning`/`value`/junctions/`plateau` deferred; do not invest in the full 30×11 validity matrix. | **answered/deferred — not blocking** (recommended: keep permissive; `06 §3` note) | none | `01-prior/01 §10` item 9; `06 §3` note; `04 §6` |
| Report decision 10 (content provenance) | Defer whether `site.plan`, `blog.start`, `produce.brief` accept `campaign_id`; card→campaign metadata is enough for now. | **answered/deferred — not blocking** (recommended: defer; revisit later) | none | `01-prior/01 §10` item 10; `06 §3` note |

## 2a. PROPOSED business architecture positions (not owner decisions; no sign-off yet)

These eight rows are the Phase B positions in `BUSINESS-ARCHITECTURE.md` §13. They do **not**
alter the 17 canonical owner decisions or their sign-off state; each needs an owner/Board decision
before any unit or published artefact depends on it.

| ID | PROPOSED position | Recommendation | Status | Source |
|---|---|---|---|---|
| P-BA-01 | Adopt the Business layer in the programme architecture (extend C-U9/C-U6 or a separate Phase B unit) | Adopt; keep this draft as input until signed | PROPOSED | `BUSINESS-ARCHITECTURE.md` §13; `03-sources/06-framework-application.md` Table B #10 |
| P-BA-02 | Adopt business-service catalogue `BS-01…BS-22` (21 active; `BS-11` deferred with C-11); new BS-18…BS-22 | Adopt active 21; keep BS-11 deferred | PROPOSED | `BUSINESS-ARCHITECTURE.md` §6 |
| P-BA-03 | Adopt actor/role/function/process/object catalogues (`BA`, `BR`, `BF`, `BP`, `BO`) | Adopt baseline; confirm owner-seat names | PROPOSED | `BUSINESS-ARCHITECTURE.md` §3, §7–§9 |
| P-BA-04 | Adopt the RACI accountability matrix and capability × value-stream stage matrix | Adopt sourced cells; leave unknown cells GAP | PROPOSED | `BUSINESS-ARCHITECTURE.md` §3.3, §5 |
| P-BA-05 | Author KPI/measure set and capability heat-map criteria; Goal/Objective/Service view | Follow-up; no invented targets | PROPOSED | Table B #8/#9; §10 |
| P-BA-06 | Board charter, compliance categories/waiver cycle, contract chain | Follow-up under C-19/C-02; do not invent charter text | PROPOSED | Table B #4/#5 |
| P-BA-07 | RCDA solution-architecture decision cycle and runway | Adopt under C-02/C-19 or declare out of scope | PROPOSED | Table B #1 |
| P-BA-08 | Publication route for the Business-layer model (single programme model vs separate Phase B model), binding ownership, and seeding the missing Phase B `artifact_type` rows (`business_footprint`, `functional_decomposition`, `value_stream_stages`) | Keep separate Phase B draft now with one binding (`business_capability_map`); extend standard/seed and reconcile at C-U9/C-U6 after sign-off | PROPOSED | `BUSINESS-ARCHITECTURE.md` §13–§14; `crates/store/src/architecture.rs` |

## 3. Sign-off record (to be completed by the owner / Architecture Board)

Every field below is blank (`—`); no decision, decision date or adoption date has been recorded. Authority: the Architecture Board approves the artefact under `SPEC_V2 §8.1`; the owner signs the decision record (next `D#` in `docs/SPEC_V2.md`) and the adoption date; sessions prepare evidence and recommendation only and never write `approved_by`/`owner` rows (`01 §3`). Sign in the order of the minimal checklist in `ARCHITECTURE-VISION.md` §12 (`06 §3`).

| Register ID | Signed by (owner / Architecture Board) | Decision date | Adoption date |
|---|---|---|---|
| R-01 | — | — | — |
| R-02 | — | — | — |
| R-03 | — | — | — |
| R-04 | — | — | — |
| R-05 | — | — | — |
| R-06 | — | — | — |
| R-07 | — | — | — |
| R-08 | — | — | — |
| R-09 | — | — | — |
| R-10 | — | — | — |
| R-11 | — | — | — |
| R-12 | — | — | — |
| R-13 | — | — | — |
| R-14 | — | — | — |
| R-15 | — | — | — |
| R-16 | — | — | — |
| R-17 | — | — | — |

**Notes on the legacy IDs.** `O-1…O-12` are defined in `02 §7`; `D-1…D-12` in `03 §8`; `D-01…D-08` in `01-prior/01` are prior-report drift findings (a different family), and `D1–D87` are `SPEC_V2` decision ids (see `GLOSSARY.md`). Legacy `O-3` is referenced by two 06 §3 rows (R-04 and R-14); `D-1` is referenced by R-01 and R-02; `D-5` by R-06 and R-07 — the register keeps one row per canonical decision and preserves the original citation in the crosswalk column (`04 §7`; `06 §3`). The audit §7 list has 13 items; item 14 (AP-03/AP-11/AP-09/AP-04 owner rows) was added in `04 §8` (`06 §3` cites "audit 14a").
