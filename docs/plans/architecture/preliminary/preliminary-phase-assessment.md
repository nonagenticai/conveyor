---
document: architecture/preliminary/preliminary-phase-assessment
version: 1
status: draft
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: architecture-design
related_project: T9, P0
rationale: the TOGAF ADM Preliminary Phase assessment executed 2026-12-19 for the conveyor (repo, product, runtime) and Claude Code (agents/skills) — the architecture capability, the enterprise and the work coming next.
---

# Preliminary Phase assessment — the conveyor and Claude Code (agents/skills)

**Executed 2026-12-19** (TOGAF ADM Preliminary Phase, owner direction). Measured against
`origin/main` `12ce8da82f` and the #3100 package on `origin/issue/3100-archimate-architecture-docs`
(PR #3123, not yet on main). Every fact below is read from the named file or receipt; an item
without evidence is recorded as a gap, never a score.

## 1. Scope and method

Two subjects, three surfaces:

| Subject | Surface | What it is |
|---|---|---|
| **the conveyor** | repo / product / runtime | the architecture capability instruments (T9: tables, actions, tests, seed) and the conveyor runtime agent layer (`capability_agent`, `job_catalogue`, `job_binding`, `job_authority`, `seed/role-*.json`) |
| **Claude Code (agents/skills)** | harness | repo `.claude/skills` (30) and `.claude/agents` (4); global `~/.claude/skills` (~126) and `~/.claude/agents` (51); hooks |

Six read-only assessments were run in parallel on disjoint scopes — capability as-built, Claude
Code harness skills/agents, conveyor runtime agent layer, enterprise and decided baseline, work
coming next, governance state — and integrated here. Sources: `docs/plans/T9-architecture-capability.md`
§4.2–§4.4; `docs/plans/P0-programme-definition.md` §3.14; `docs/SPEC_V2.md` §8.1; the #3100 package
(`ARCHITECTURE-VISION.md`, `BUSINESS-ARCHITECTURE.md`, `DECISION-REGISTER.md` §1a/§2a/§2b,
`03-sources/06-framework-application.md`, `TRACEABILITY.md`, `UNITS.md`); `docs/evidence/t9-live/`;
`docs/evidence/audit-2904/`; `docs/plans/inception/agent-layer/`.

## 2. The six Preliminary foundations — current state

The six things `SPEC_V2.md` §8.1 and `docs/plans/P0-programme-definition.md` §3.14 establish before
architecture work starts.

| Foundation | Conveyor repo (instruments) | Claude Code harness | Conveyor runtime agent layer |
|---|---|---|---|
| **1. Principles catalogue** | BUILT: `architecture_artifact(type='principles_catalog')`, entries, Board approval. PF-1 v5 `AP-01…AP-33` (20 core + 13 data) adopted 2026-12-19 (R-01/R-02) and re-authored by #3146: snapshot `docs/architecture/principles/catalogue.v5.json`, checked SPEC §3 projection, v5 receipt and the `ap-01…ap-33` P0 model/views | `principles-author` skill installed in `.claude/skills` (harness-only); `programme-architect` and `standards-author` cite principles | no runtime role owns principles; no seeded grant names `principles_catalog` |
| **2. Tailored ADM profile** | BUILT: `adm_profile` (`migrations/0054_architecture.sql:48-72`), `architecture.profile_get`/`profile_tailor`; live adopted profile `conveyor-software-delivery` v3, adopted 2026-11-19, board decision `01a1f2c8-…`, phase set preliminary–h, contract kinds a→SoAW, f→delivery_contract, g→statement_of_intent, h→request_for_architecture (`docs/evidence/t9-live/architecture-reads-20261210T194140Z.json` profile_get) | no profile skill | no runtime role owns profile tailoring |
| **3. Artefact standard + repository** | BUILT: `artifact_type` (64 seeded rows `crates/store/src/architecture.rs` `seed_standard_tx`; grown 36→38→41→47→64 through migrations 0168, 0282, 0285 and 0286), `architecture_artifact*` tables, 11 `architecture.artifacts_*` actions + `types_create` + `repository_search` (45 `architecture.*` actions in all); tests `crates/api/tests/architecture_artifacts.rs`. **Taxonomy + mandatory metadata standard ADOPTED** (#3114; `artifact-taxonomy-and-metadata.md`), 39 seeded diagram keys (32 ArchiMate 3.2, 6 UML 2.5.1, 1 BPMN 2.0) | `archimate-modeller`, `uml-modeller`, `bpmn-modeller`, `standards-author` and the installed `artifact-taxonomy` skill author to the standard | `architect` and `solution_architect` carry artefact/contract grants |
| **4. Architecture Board** | BUILT: `governance_body(kind='architecture_board')` (`migrations/0054_architecture.sql:75-101`), `architecture.board_open\|get\|list\|decide\|sit_open\|sit_decide`. Live row `conveyor-architecture-board` active v2 with charter, commissioning authority, decision limits, members (`docs/evidence/audit-2904/t4-board-decide.out`) | `architecture-board-operation` skill installed in `.claude/skills` (harness-only); `programme-architect` names the Board as approver | Board is a `governance_body` row, **not a runtime role or binding**; the only board-named job is governance-only `board` (Programme Board, `seed/programme-definition.json`) with no link. **Design Board prepared, live-pending**: kind permitted and charter prepared in `design-board-charter.md`; no live row is claimed |
| **5. Governance, compliance, contracts, waivers** | BUILT: `architecture_contract` (4 kinds, `migrations/0054_architecture.sql:103-142`), `architecture_compliance_review` (6 levels, `:247-279`), `architecture_waiver` (`:281-306`); actions `contracts_*`, `reviews_*`, `waivers_*`; live: 23 reviews, four contract kinds live. **Delivered locally (live-pending):** governance baseline adopted (`governance-baseline.md`, #3118) — Design Board hand-off, six compliance categories mapped to review levels, waiver/PDCA cycle, contract chain and risk integration; the stored review calendar (`architecture_review_calendar`, migrations 0280/0283); governance procedure drafts PR-ARCH-11–14 (compliance review, waiver and PDCA review calendar, phase advance, Board lifecycle) in `docs/plans/procedures/architecture-and-pm-procedures.md` (drafted, not published). **Remaining gaps:** no live waiver receipt; `waivers_close`/`waivers_renew` UNPROVEN in `docs/evidence/claims.json`; no live Design Board row | global skills `compliance-exceptions-waivers`, `governance-management`, `governance-policies`, `risk-management`; repo skills `architecture-board-operation` and `architecture-rcda` cover the waiver/PDCA and RCDA cycles (harness-only, installed) | no runtime role named owner of review/waiver; `quality_manager` reads compliance and escalates waivers |
| **6. Maturity + Skills Framework + capability project plan** | INSTRUMENTS BUILT: `architecture_maturity` (9 dims 0–5), `architecture_skill_assessment` (7 categories), `architecture.maturity_assess\|maturity_plan\|maturity_list`, `skills_assess\|skills_list`. **Recorded baseline exists** in `docs/evidence/t9-live/architecture-reads-20261210T194140Z.json` (maturity stage "under development (baseline 2026-11-19)", scores 1–3; 6 roles × 7 categories) — but the reconstructed T9 maturity-assessment document says "No measured score is claimed by this rework" and the receipt carries a **duplicate maturity group** (ART.16), with a destructive approval-gated removal path added (#3154, `architecture.assessments_remove`). Model/milestones/paths authored (#3113); **capability project plan prepared** in `ADM-PHASES.md` §8.3 (`ADM-P-GAP-05` live-pending; no live row claimed) | `architecture-maturity`, `strategy-architect`, `strategic-architect`, `enterprise-architect` and `architecture-board-operation` playbooks installed in `.claude/skills` (harness-only; no live assessment or adoption claimed) | migration 0286 adds `owner_role` (default `architect`) and the composite `(tenant_id, job_key) → job_catalogue` FK `NOT VALID`; `architecture.skills_assess` validates the catalogue `job_key`/`role`; `architect` is the runtime owner of the assessments (never a person or an approval) |

**Decided and delivered by this session's claims:** maturity model and Skills Framework
(`architecture-maturity-model.md`, `architecture-skills-framework.md` — #3113); governance baseline
(#3118); TOGAF taxonomy and metadata standard (#3114); RCDA practice (#3112). The four issues are
claimed on `issue/3113-arch-maturity-skills`, `issue/3118-governance-integration`,
`issue/3114-togaf-taxonomy-metadata`, `issue/3112-rcda-practice`; the other seven #3100 follow-ups
(#3111, #3115–#3117, #3119–#3121) remain `status:ready`.

## 3. The enterprise — as-is and decided baseline

**Owner decisions 2026-12-19 (signed, decision and adoption date 2026-12-19):** R-01…R-17
(principles PF-1 v5 `AP-01…AP-33`; capability catalogue `C-01…C-22` — 22 defined, 21 active, C-11
deferred; data architecture `0226`–`0228`; no seed import (R-14); trace meta column (R-17));
P-BA-01…P-BA-08 (Business layer; RACI seats; KPI set; Board charter/Design Board/compliance
categories/waiver cycle/contract chain; RCDA; 3 `artifact_type` rows via DB/migration); Table B #1–#10
and Table C (all adopted as follow-ups). The decision record lives in the #3100 package
(`DECISION-REGISTER.md` §1a/§2a/§2b/§3); Board approval of the artefacts remains under C-19 /
`SPEC_V2 §8.1` and no Board approval row is claimed.

**Capability catalogue (7 L1 domains, 21 active):** strategy_architecture `C-18/C-02/C-19/C-20`;
programme_benefits `C-01/C-21`; organisation_governance `C-05/C-06`; delivery_operations
`C-03/C-04/C-09`; market_content `C-10…C-15` (C-11 deferred); measurement_data `C-07/C-16/C-22`;
platform_tools `C-08/C-17`. Value streams `VS-01…VS-03` with stages `ST-01…ST-14`; courses of
action `COA-01…COA-07` (model-only).

**ADM phase coverage (package `ARCHITECTURE-VISION.md` §8):** Preliminary Partial (principles
covered; tailored profile content, terminology register, capability project plan absent);
A Partial; B Decided 2026-12-19; C Data Covered (strongest); **D Technology GAP/thin**; E Partial
(two COA schemes unreconciled); F Covered; G Partial (G-07: 100 of 151 live contracts carry no
compliance review, measured 2026-12-16); H Partial (one table row only).

**Open gaps carried (not resolved here):** G-01…G-07 in the package (`ARCHITECTURE-VISION.md` §3),
G-01…G-13 in the programme gap closure (`docs/plans/architecture/future-state.md:34,313-325`; also
`plateau-plan.md:131`), and GAP-01…GAP-14 (`TRACEABILITY.md`); P0 model re-keyed to `ap-01…ap-33` and the v5 artefact id by #3146; the 14 canonical delivery units (P-U1, P-U2, P-U3, C-U0…C-U9, DU4) are unsplit into
issue contracts; Phase D and E are thin; no live `models.*` publish; the programme-architecture page
cited PF-1 as the old SPEC §3 P-series "adopted unchanged" before #3146 re-keyed it to the one PF-1 v5 catalogue AP-01…AP-33.

## 4. Work coming next — the sequenced plan

**Wave 0 — land the decision package.** Merge PR #3123 (`Closes #3100`) so
`docs/conveyor-strategy-architecture-2026-12-19/` exists on main; clear the #3122 gate-evidence
refight.

**Wave 1 — Preliminary follow-ups (T9, all `status:ready`; this session claims the four
Preliminary-owned):** #3113 (maturity + Skills Framework), #3118 (governance/risk: Board charter,
Design Board, compliance categories, waiver/PDCA, contract chain), #3114 (TOGAF artefact taxonomy
+ mandatory metadata), #3112 (RCDA cycle + runway). Still unclaimed: #3111 (Business layer in
C-U9/C-U6 — touches `crates/store/src/architecture.rs` as #3114 does, sequence or keep additive),
#3115 (plateau profile — touches `crates/domain/src/profile/archimate.rs` as #3111), #3116 (Table C
artefacts), #3117 (DB-is-truth refactor — overlaps C-U1/C-U0/DU4), #3119 (OUT catalogue + edges;
must land before C-U9 publishes), #3120 (R-03 P# report refactor), #3121 (KPI set + heat-map +
Goal/Objective/Service view).

**Waves 2–5 — the 14 canonical units (from `UNITS.md`):** W1 P-U1, C-U1, C-U2, C-U3;
W2 C-U0 (after P-U1) → P-U2; C-U9 (after C-U1, C-U2, C-U3, P-U1); C-U4 (after C-U2, C-U1, C-U9);
W3 C-U5 (after C-U4), C-U7 (after C-U5), C-U8 (after C-U3/C-U4/C-U5), P-U3 (after P-U2);
W4 C-U6 (after C-U7) and DU4 (later release). Migrations: `0226`=C-U4, `0227`=C-U1, `0228`=DU4;
re-check `migrations/README.md` at pickup (main ends `0225`). File conflicts: C-U1→C-U4 share
`migrate.rs`; #3114/#3111 share `crates/store/src/architecture.rs`; #3115/#3111 share
`crates/domain/src/profile/archimate.rs`.

**Residual programme work (tracked, not units):** P0 model `p1…p10` → `ap-01…ap-33` landed by #3146 (P-U1/P-U2); the derivation/realization refresh and phase-gate hardening remain P-U3;
OUT catalogue and the GAP-01…11/14 disconnected families (#3119); Phase D/GAP thin and Phase E
COA reconciliation; closure debt 327 items over 117 reviews (303 carried by 41 issues, owners
#3042/#3064–#3069); claims ledger at `docs/evidence/claims.json` (3,565 rows: 3,120 PROVEN,
427 UNPROVEN, 17 HONEST-EMPTY, 1 MISSING; the 2026-12-16 `PROGRAMME-PROGRESS.md` snapshot was
3,342 rows: 2,990 PROVEN / 324 UNPROVEN / 17 HONEST-EMPTY / 8 MISSING / 3 FALSE).

## 5. What this session lands

The preliminary-phase deliverables are written through the four claimed follow-up lanes (one issue
= one branch = one PR, `Closes #<n>`):

| Issue | Branch | Deliverable |
|---|---|---|
| #3113 | `issue/3113-arch-maturity-skills` | `architecture-maturity-model.md` (9 dims, 0–5, baseline, Stage 1/Stage 2, AS-06 deconfliction), `architecture-skills-framework.md` (7 categories, baseline, stage mapping, role paths), this assessment |
| #3114 | `issue/3114-togaf-taxonomy-metadata` | `artifact-taxonomy-and-metadata.md` — the TOGAF artifact chart as the required inventory, metadata standard |
| #3118 | `issue/3118-governance-integration` | `governance-baseline.md` — Board charter, Design Board, six compliance categories, waiver/PDCA, contract chain, risk integration |
| #3112 | `issue/3112-rcda-practice` | `rcda-practice.md` — RCDA decision cycle procedure map and architecture runway practice |

## 6. Correction note (2026-12-24)

The 2026-12-19 assessment's §2 rows are updated in place to the current delivered state; the
count history is recorded here. The seeded `artifact_type` standard (`seed_standard_tx`) now
carries **64 rows**, grown 36 → 38 (migration `0168`: `class_diagram`, `sequence_diagram`) → 41
(migration `0282`: three Phase B business diagram types) → 47 (migration `0285`: six Phase D
technology types) → 64 (migration `0286`: two UML diagram types, thirteen ArchiMate 3.2
standard viewpoints and two Preliminary catalogs). The taxonomy and metadata standard in
`artifact-taxonomy-and-metadata.md` is adopted (#3114), the seeded diagram keys are 39 (32
ArchiMate 3.2, 6 UML 2.5.1, 1 BPMN 2.0) and their lead-role/skill/procedure ownership is
recorded in `docs/plans/procedures/diagram-development-procedures.md` and
`docs/plans/architecture/architecture-roles-and-capabilities.md` §7. The governance baseline
(`governance-baseline.md`, #3118) is adopted with the Design Board charter prepared and
live-pending (`design-board-charter.md`); the governance procedure drafts PR-ARCH-11–14 are
authored in `docs/plans/procedures/architecture-and-pm-procedures.md` (drafted, not published);
migration `0287_skill_assessment_links.sql` links the skills assessment to `job_catalogue` and
names `architect` the runtime owner; and the `principles-author`, `architecture-board-operation`,
`architecture-maturity`, `strategy-architect` and line-management role playbooks are installed
in `.claude/skills` (harness-only, no live adoption claimed).

## A2 truth-pass verification (2026-12-26)

Verified at `origin/main@2546fb7273`: PF-1 v5 is 33 entries AP-01…AP-33
(`docs/architecture/principles/catalogue.v5.json` entries), the tailored profile
`conveyor-software-delivery` v3 carries phase set Preliminary…H and contract kinds a/f/g/h, the
artefact standard carries 64 seeded `artifact_type` rows, the Architecture Board row is live with
the Design Board charter prepared and live-pending, and the maturity/skills baseline is the
2026-11-19 reading (9 dimensions, 7 categories; duplicate maturity group ART.16 measured
present). The stale AP-01…AP-20 namespace in the dated 2026-12-19 package is recorded as A2-F-11
in `docs/plans/architecture/a2-findings-register.md`.
