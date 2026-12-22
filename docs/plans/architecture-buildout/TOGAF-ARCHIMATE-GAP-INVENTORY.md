# TOGAF / ArchiMate feature inventory — measured 2026-12-22

**Question (owner, 2026-12-22):** are there still a lot of TOGAF / ArchiMate features to
implement in conveyor — and if not, focus on the split of architecture roles (strategic,
enterprise, programme, solution) and the line-management / change-management architecture
capabilities.

**Method.** Every row below cites the committed source or recorded decision it is measured
from at `lane/architecture-buildout` HEAD `1d904f54fc` (after the `origin/main` `ebc76a481f`
merge). Nothing is inferred from a plan where the code or record can be read directly. The
classification is one of:

| Class | Meaning |
|---|---|
| `built` | present in the tree and statically covered by a test or harness |
| `decided-deferred` | deliberately out of scope by a recorded owner decision (not a gap) |
| `live-pending` | built, but its live act (publish/approval/live row) has not run |
| `absent-buildable` | genuinely absent and buildable locally without a live act |

## 1. Answer at a glance

| Surface | State | Class |
|---|---|---|
| ArchiMate 3.2 element kinds | 32 of 61 registry concepts in the profile; 29 deferred by decision | `decided-deferred` |
| ArchiMate 3.2 relationship legality | 11 relationship kinds; SameLayer for 4 structural kinds, Any for the rest; full 32×11×32 matrix not transcribed by decision | `decided-deferred` |
| ArchiMate views / viewpoints | 2 view kinds (`diagram`, `archimate_view`); 5 authored strategy viewpoints in `archimate-modeller`, pinned by `crates/domain/tests/profile_viewpoints.rs` | `built` |
| ArchiMate exchange | `models.export_xmi`, `models.import_xmi`, `models.export_bpmn` (`crates/actions/src/model/exchange.rs`) | `built` |
| TOGAF ADM phases Preliminary…H | phase gate, `architecture.phases_advance`, phase artefacts, tailored profile (`architecture.profile_tailor`) | `built` |
| TOGAF governance | Architecture Board, 4 contract kinds, 6 compliance levels, waivers + PDCA review calendar, iterations, maturity (9 dims), skills framework (7 cats), repository search | `built` |
| TOGAF artefact standard | 41 seeded `artifact_type` rows (`crates/store/src/architecture.rs:726`), mandatory metadata standard + taxonomy | `built` |
| ADM phase content (A/D/E/H) | authored (#3157): phase D/E/H/A artefacts with 24 explicit GAP rows | `built` content / `live-pending` rows |
| Architecture procedures | 14 procedure drafts `PR-ARCH-01…14` (96 steps, 55 scenarios) in `docs/plans/procedures/architecture-and-pm-procedures.md` | authored drafts / `live-pending` publication |
| ArchiMate model content | 143-element programme target model; 156-element programme strategy model; 164-element business model; 5 bound views | `built` / model publish `live-pending` |
| **Architecture role split & capabilities** | generic `architect` role only beside `solution_architect`/`programme_architect` (standby) and draft `system_architect`; no strategic or enterprise architect role; no line-management vs change-management capability split | **`absent-buildable`** before this session; **landed in `e7dcfc43d1`** (§4 update) |

**Conclusion.** The TOGAF / ArchiMate surface is largely built. The only sizeable items left
are (a) the 29 deferred ArchiMate kinds and the relationship matrix — **recorded as deferred
by owner decision, not gaps** — and (b) the **architecture role and capability split** the
owner names: it was genuinely absent. This session built the role split and the two
governance capabilities (`e7dcfc43d1`, §4 update) rather than reopening the deferred ArchiMate
profile.

## 2. ArchiMate 3.2 surface

### 2.1 Element kinds — 32 of 61

Source: `crates/domain/src/profile/archimate.rs:1-19,25-163`; pins
`crates/domain/src/profile/mod.rs:236-247,297-330`.

| Layer | In profile | Deferred | Examples of deferred kinds (documented in the source/test) |
|---|---|---|---|
| Business | 6 | 7 | collaborations, events, interactions, `business_function`-adjacent kinds |
| Application | 4 | 5 | collaborations, events, interactions, `application_process` |
| Technology | 4 | 9 | collaborations, events, interactions, `technology_function` |
| Physical | 0 | 4 | the whole physical layer (`equipment`, `facility`, …) |
| Strategy | 4 | 0 | — |
| Motivation | 7 | 3 | `value`, `meaning`, … |
| Implementation & Migration | 5 | 0 | completed by Table B #7 (2026-12-19): `work_package`, `deliverable`, `implementation_event`, `plateau`, `gap` |
| Composite / other | 2 | 1 | `junction`; `product`, `contract`, `representation` documented as out of profile |

The module header records the reason: the deferred kinds are unused by the render map or
cannot round-trip through the exchange format, and *"adding one later is a data change, not a
code change"* (`archimate.rs:11-13`).

### 2.2 Relationships — 11 kinds, permissive legality

Source: `crates/domain/src/profile/archimate.rs:165-213`; `crates/domain/src/profile/mod.rs:16-23`.

- 11 relationship kinds: `composition`, `aggregation`, `assignment`, `realization`, `serving`,
  `access`, `influence`, `triggering`, `flow`, `specialization`, `association`.
- Legality: `composition`, `aggregation`, `specialization`, `association` must join two
  elements of the same layer; the other seven are unrestricted.
- The full 32×11×32 ArchiMate table is **not** transcribed — a deliberate stance: *"a rule that
  rejects a legal model is worse than one that misses an illegal edge"* (`profile/mod.rs:22-23`;
  owner decision 2026-12-19, Table B #7, `DECISION-REGISTER.md` §2b).

### 2.3 Views, viewpoints, exchange, render

- View kinds: `diagram`, `archimate_view` (`archimate.rs:216`); no ArchiMate named diagram kinds.
- Viewpoints: the `archimate-modeller` skill's `### Viewpoints` tables carry 5 strategy viewpoint
  keys (`stakeholder_map`, `driver_goal_objective`, `business_capability_map`,
  `value_stream_map`, `benefits_diagram`), every edge kind checked against the 11 profile
  relationships by `crates/domain/tests/profile_viewpoints.rs`.
- Exchange: `models.export_xmi`, `models.import_xmi`, `models.export_bpmn`, `models.render`
  (`crates/actions/src/model/exchange.rs:1-31`).
- Model action surface (measured in `crates/actions/src/model/`): `models.*` 16, `model_elements.*`
  4, `model_relationships.*` 4, `model_views.*` 6, `view_objects.*` 3.

## 3. TOGAF ADM and governance surface

### 3.1 Actions and tables

- `architecture.*` actions: **45** declared in `crates/actions/src/architecture.rs` (artefacts,
  types, profile, iterations, contracts, phases advance, reviews, waivers, board, maturity,
  skills, assessments_remove, repository search).
- Registry census: **1204 served actions** (`check-registry-invariants.py --check`), **308
  tables / 3811 columns** (`check-data-architecture.py --check`, 240 migrations).
- `artifact_type` rows: **41** seeded in `crates/store/src/architecture.rs:722-1160` (18
  mandatory across Preliminary…H; 23 optional across phases B/C).
- Contract kinds (4): `statement_of_architecture_work` (a), `delivery_contract` (f),
  `statement_of_intent` (g), `request_for_architecture` (h)
  (`docs/plans/architecture/preliminary/governance-baseline.md` §5).
- Compliance levels: 6 (`COMPLIANCE_LEVELS`, `crates/domain/src/architecture.rs`;
  `migrations/0054_architecture.sql:247-279`).
- Waiver + PDCA review calendar: `migrations/0054_architecture.sql:281-306`,
  `0241_waiver_review_calendar.sql`, `0244_waiver_review_calendar_tenant_fk.sql`.
- Architecture Board: `governance_body(kind='architecture_board')`, actions `board_*` /
  `board_sit_*`.

### 3.2 ADM phase content (authored #3157, rows live-pending)

Source: `docs/conveyor-strategy-architecture-2026-12-19/05-model/ADM-PHASES.md` and
`ADM-PHASE-ARTEFACTS.json`.

| Phase | Authored content | Gaps recorded |
|---|---|---|
| Preliminary | principles catalogue AP-01…AP-33, profile, tailored ADM profile — built | live board/SoI receipts pending |
| A Architecture Vision | Statement of Architecture Work (prepared), `stakeholder_map` (8 entries), `requirements_catalog` (22 entries) | 7 explicit GAP rows (`ADM-A-GAP-01…07`) |
| B Business Architecture | capability model, value streams, 41-row artefact standard (#3111/#3151) | — |
| C Data & Application Architecture | data entity catalogue, application matrices | — |
| D Technology Architecture | technology baseline (18), target (12), `technology_standards` (20) | 4 GAP rows (`ADM-D-GAP-01…04`: no `technology_portfolio` artifact_type; matrices absent; no technology-layer model elements; live row pending) |
| E Opportunities & Solutions | COA reconciliation (6), `gap_analysis` (12), `candidate_solutions` (7) | 9 GAP rows (`ADM-E-GAP-01…09`) |
| F Migration Planning | `implementation_migration_plan` artifact_type; plateau roadmap | — |
| G Implementation Governance | compliance review, waiver, Phase-G gate (`architecture_soi_missing`, `architecture_review_missing`, `architecture_artifact_model_stale`) | G-07 live coverage (`#3185`, live, held) |
| H Architecture Change Management | 7 change triggers, `CHG-01`, `request_for_architecture` prepared | 4 GAP rows (`ADM-H-GAP-01…04`) |

24 explicit GAP rows remain across A/D/E/H — each is recorded as a gap because no source states
the item; none is invented.

### 3.3 Procedures

`docs/plans/procedures/architecture-and-pm-procedures.md`: 14 procedure drafts
`PR-ARCH-01…14`, 96 steps, 55 scenarios. All are drafts; no procedure row is published by the
lane (T17 authoring route publishes them with a distinct approver). 13 of the 14 name
"programme architect (R-H04)"; PR-ARCH-05 names programme manager (R-H03) only — a direct
consequence of the absent role split.

Evidence/drafts for publication: `docs/evidence/governance-baseline/procedures-publication-prepared.md`,
`docs/evidence/architecture-preliminary/rcda-procedures-publication-prepared.md`.

### 3.4 Model bindings (WP-14, #3164 C-U6)

- `models.traceability` returns `bindings` (`BindingCompletenessOut`): 21 active capabilities,
  3 value streams, campaigns/outcomes/strategy sets; `unbound[]`, `duplicates[]`; element counts
  21/3/14/7/33 (`crates/store/src/model_binding.rs`, `crates/actions/src/model/tools.rs`).
- Committed mirror `docs/architecture/programme/manifest.json`: `status: live-pending`,
  `content_hash: null` — no live `models.publish` has run. CU6.1's live clause is **pending**;
  `scripts/ci/tests/arch_programme_model_bindings.sh CU6.1` prints `LIVE-PENDING` and is not
  recorded as accepted.
- 5 Business-layer views bound in `docs/architecture/conveyor-strategy/manifest.json`.

## 4. The remaining gap: architecture roles and capabilities

**Update (same session, `e7dcfc43d1`).** This section records the pre-split state measured
when the inventory was committed. The role split and the two capability packs landed after it:
`strategic_architect` and `enterprise_architect` active roles + draft `domain_architect`,
skills `strategic-architect` and `enterprise-architect`,
`docs/plans/architecture/architecture-roles-and-capabilities.md`,
`docs/plans/procedures/line-management-architecture-procedures.md` (LMA-AS-1) and
`docs/plans/procedures/change-management-architecture-procedures.md` (CMA-AS-1), harness
`scripts/ci/tests/architecture_roles_split.sh`. The table below is the measurement that
justified that work.

Measured in the seeds and skills:

| Thing | State |
|---|---|
| `seed/organisation.json` architecture jobs | `architect` (active, bound, generic), `solution_architect` (active, bound), `system_architect` (draft), `programme_architect` (draft, standby escalation target), `architecture_board` (draft, governance-only), `guideline_methodologist` (draft) |
| Harness skills | `strategy-architect` (Motivation/Strategy model authoring), `programme-architect`, `solution-architect`, `archimate-modeller`, `architecture-board-operation`, `architecture-maturity`, `architecture-rcda`, `artifact-taxonomy`, `principles-author` |
| Role split (strategic / enterprise / programme / solution) | **absent** — no strategic architect, no enterprise architect, no domain architect; `architect` carries both line and change duties |
| Line-management architecture capability | **absent** as a named capability — no own procedure set, no artifact standard, no role ownership |
| Change-management architecture capability | **absent** as a named capability — no JIT-architecture procedure, no architecture-runway enabler intake procedure, no separate artifact standard |
| Game reference floors | `.worktrees/gemba-cinematic-ui/crates/walk-game/data/building.json`: S2 Strategic 2 (C-level: BMC/OM/GTM), S1 Strategic 1 (Enterprise architecture, Architecture Board), T2 Tactical 2 (Central change office, Portfolio offices), T1 Tactical 1 (Programme offices), O2 (Domain architecture, Solution architecture) |
| Owner direction recorded | `DECISION-REGISTER.md` R-15: line management (continuous) beside the architecture/portfolio/programme/project change machine (non-continuous) |

This was the only `absent-buildable` block of size in the measured surface; it was built in
the same session (`e7dcfc43d1`) as `docs/plans/architecture/architecture-roles-and-capabilities.md`
with its seed, skill, procedure and standard landing (`scripts/ci/tests/architecture_roles_split.sh`).

## 5. Backlog if the owner ever wants the deferred ArchiMate items

Recorded so the option is visible, not opened here (recorded decision: deferred):

1. Extend `ELEMENT_KINDS` with the 29 deferred registry concepts (physical layer + the
   event/interaction/collaboration kinds) and their render-map / XMI round-trip coverage;
   `crates/domain/src/profile/mod.rs` pins 32 → updated count.
2. Transcribe the ArchiMate 3.2 relationship-legality matrix (replaces the permissive stance,
   which is an explicit 2026-12-19 decision and would need a new owner decision).
3. Add the missing `technology_portfolio` artifact type and the Phase D matrices/diagrams
   recorded as `ADM-D-GAP-01`/`02`.
4. Publish the 14 architecture procedures and record the live ADM phase artefacts (live acts —
   owner/Board, not this session).
