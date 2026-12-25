# Architecture buildout — verified programme record

> **Snapshot note (2026-12-22):** this file is a read-only live snapshot taken 2026-12-21 recording
> tranche 17 `planned` and the five projects `draft`. The **#3184 activation ran 2026-12-21** — see
> `STATE.md` session 6 and `docs/evidence/architecture-buildout/t17-activation/`: tranche 17 is now
> `authorised` v2, the five ARCH projects are `active` v3, PR #3317 is open (`checks-shard (4)`
> pending at the 2026-12-22 check; earlier handoff recorded it failing). The live record is
> therefore authorised/active now; the values below are historical as of the snapshot and
> `STATE.md` is the source of truth.

Verified 2026-12-21 against the live `conveyor` DB (read-only SELECTs on strato) and GitHub (read-only). `[Qn]` tags are defined below. No live record was modified.

## 1. Programme and Tranche 17

| Field | Value |
|---|---|
| Programme | id `01a1d039-0d24-7d16-ae52-4841e96ccfac`, tenant `01a1cf6d-23af-7e0e-8b07-89c8f06bafb4` (`nonagentic`), name `conveyor buildout`, status `active`, version `2`, `owner_user_id` null; created 2026-11-12 15:46:02+01, updated 2026-11-29 15:20:50+01 [Q1] |
| Tranche 17 | id `01a29281-cf55-7e8a-82bb-903f1b6a28e5`, number `17`, name `Tranche 17 — Architecture buildout`, state `planned`, version `1`; created = updated 2026-12-20 09:11:50+01 [Q2] |
| Tranche 17 authorisation | `authorised_at` null, `authorisation_review_id` null, `review_at` null; 0 `programme_tranche_review` rows [Q2] |
| Preceding tranche 16 | id `01a249bc-72eb-7056-b6d7-b7f0cfcdfbe6`, number 16, name `Tranche 16`, state `planned`, version `2`, `authorised_at`/`authorisation_review_id` null, `review_at` 2027-01-15 01:00:00+01 [Q2] |
| Tranche 15 | state `authorised`, `authorised_at` 2026-12-15 11:53:46+01, `authorisation_review_id` `01a27956-49c7-70ef-96a9-f24b3e79e6a3` [Q2] |

Entry criteria (verbatim) [Q2]: "the owner-authorised architecture buildout follows the 2026-12-19 architecture decisions (#3100) and the TOGAF architecture capability precedence; the 29 architecture units are opened and wave 1 (#3146–#3149) is in flight".

Exit criteria (verbatim) [Q2]: "every project milestone is met with published evidence: Preliminary foundations complete, PF-1 v5 and citation truth published, capability catalogue and data truth live, Motivation/Strategy model core bound and traced, Phase B business layer and strategy artefacts authored, and the live ADM gate enforced; the review records continue, pause or stop".

## 2. Five projects in Tranche 17

All five: `programme_id` above, `tranche_id` `01a29281-cf55-7e8a-82bb-903f1b6a28e5`, status `draft`, version `2`, `phase_code`/`programme_stage` empty; each has one `project_tranche_membership` row (tranche 17, effective_from 2026-12-20) [Q3][Q4]. Each `meta` carries `tranche: 17`, `track: architecture`, `plan_status: active`, `start_state: pending`, `start_reason: project_not_active`, `measured_status: proposed`, and `start_detail` "<KEY> is not active (draft); only an active project can start work" [Q3].

| Key | id | Name | meta.adm_phase | Project-brief output |
|---|---|---|---|---|
| ARCH-PRELIM | 01a29281-ea0a-765f-8ef6-2b5f0d015b7e | ARCH-PRELIM — Preliminary foundations, governance & harness | Preliminary | absent: 0 docs / 0 artefacts / 0 deliverables / 0 baselines [Q8] |
| ARCH-PRINCIPLES | 01a29282-42d1-725f-b781-b520b50b6b6b | ARCH-PRINCIPLES — PF-1 v5 principles & citation truth | Preliminary | absent: 0 / 0 / 0 / 0 [Q8] |
| ARCH-DATA | 01a29282-637c-76e6-8ce2-c2f8c39a71f4 | ARCH-DATA — Capability catalogue, data truth & portfolio | C | absent: 0 / 0 / 0 / 0 [Q8] |
| ARCH-MODEL | 01a29282-86e1-788b-8aaf-0b0dae1aa37d | ARCH-MODEL — Motivation & Strategy model core and trace | A | absent: 0 / 0 / 0 / 0 [Q8] |
| ARCH-BIZ | 01a29282-a9f9-7212-8798-0311e8be4fc7 | ARCH-BIZ — Phase B business layer, strategy artefacts & live ADM gate | B | absent: 0 / 0 / 0 / 0 [Q8] |

## 3. Milestones (11) and work packages (28)

Counts by project [Q5]: ARCH-PRELIM 2 milestones / 6 work packages; ARCH-PRINCIPLES 2 / 3; ARCH-DATA 2 / 5; ARCH-MODEL 3 / 7; ARCH-BIZ 2 / 7; totals **11 / 28**. All 28 work packages have `parent_id` pointing to a milestone in the same project (unparented/non-milestone query: 0 rows), and all 28 carry non-empty `meta.verify_scenarios` and `meta.primary_issue` [Q7][Q12]. The assignment's "2/2/3/2/2; 7/5/7/6/3" does not match live in any key order; live is 2/2/2/3/2 milestones and 6/3/5/7/7 work packages (matches #3184's 2026-12-20 measurement) [Q5].

| Project | Milestone | WP | Title | Issue(s) |
|---|---|---|---|---|
| ARCH-PRELIM | M1 — Preliminary governance and capability baseline complete | P1.M1.1 | complete the architecture governance baseline — Design Board, procedures, contract chain and waiver PDCA | #3153 |
| ARCH-PRELIM | M1 — Preliminary governance and capability baseline complete | P1.M1.2 | harden the maturity and skills assessment surface — duplicate group, maturity plan, job linkage and owner | #3154 |
| ARCH-PRELIM | M1 — Preliminary governance and capability baseline complete | P1.M1.3 | publish the RCDA procedure drafts and exercise the architecture runway backlog | #3155 |
| ARCH-PRELIM | M1 — Preliminary governance and capability baseline complete | P1.M1.4 | give the Preliminary foundations their Claude Code harness skills and runtime agent-layer wiring | #3156 |
| ARCH-PRELIM | M2 — Artefact metadata and ADM phase coverage enforced | P1.M2.1 | enforce the mandatory artefact metadata in the C-02/C-U3 artefact unit | #3152 |
| ARCH-PRELIM | M2 — Artefact metadata and ADM phase coverage enforced | P1.M2.2 | close the ADM phase coverage gaps — Phase D, Phase E, Phase H and Phase A content | #3157 |
| ARCH-PRINCIPLES | M1 — PF-1 v5 published and citations re-keyed | P2.M1.1 | P-U1 re-author PF-1 v5 principles catalogue (AP-01…AP-33) with repo re-key | #3146 (primary), #3158 |
| ARCH-PRINCIPLES | M1 — PF-1 v5 published and citations re-keyed | P2.M1.2 | refactor compliance reviews that cite old P# IDs from written reports into GitHub issues (R-03) | #3120 |
| ARCH-PRINCIPLES | M2 — Derivation, realization and evidence truth | P2.M2.1 | P-U3 derivation/realization refresh, phase-gate refusal and evidence truth | #3161 |
| ARCH-DATA | M1 — Capability catalogue and data truth live | P3.M1.1 | C-U1 domain vocabulary 9→7 and DB-truth 21-capability catalogue (0232) | #3147 |
| ARCH-DATA | M1 — Capability catalogue and data truth live | P3.M1.2 | database-is-the-truth refactor — drop the capability seed import, add the trace meta column, drop business_capability, archive the retired seed script and fold the retired data principles (R-02/R-04/R-12/R-14/R-15/R-16/R-17) | #3117 |
| ARCH-DATA | M1 — Capability catalogue and data truth live | P3.M1.3 | C-U0 capability definition reconciliation docs, SPEC §8.2/D79 and framework map re-point | #3150 |
| ARCH-DATA | M2 — Strategy anchors and legacy contract convergence | P3.M2.1 | C-U4 0226 join anchors, strict campaign.create and campaign.get\|list | #3159 |
| ARCH-DATA | M2 — Strategy anchors and legacy contract convergence | P3.M2.2 | DU4 contract migration 0228 drop business_capability | #3165 |
| ARCH-MODEL | M1 — Model-backed ADM artefacts and trace bridge | P4.M1.1 | C-U2 trace_link END_TYPES 10→18 and trace meta column (0233) | #3148 |
| ARCH-MODEL | M1 — Model-backed ADM artefacts and trace bridge | P4.M1.2 | C-U3 model-backed ADM artefacts, phase-gate staleness and Board subject_kind=model | #3149 |
| ARCH-MODEL | M2 — Programme Motivation/Strategy model core and benefit trace | P4.M2.1 | C-U9 publish the programme Motivation/Strategy model core (COA/VS/ST/21 capabilities/AP-01…AP-20) | #3151 |
| ARCH-MODEL | M2 — Programme Motivation/Strategy model core and benefit trace | P4.M2.2 | C-U5 benefits.trace read and benefit_link text-ref resolution | #3160 |
| ARCH-MODEL | M3 — Strategy skill, console and model binding | P4.M3.1 | C-U7 strategy-architect skill, viewpoints and allowlist tests | #3162 |
| ARCH-MODEL | M3 — Strategy skill, console and model binding | P4.M3.2 | C-U8 console Motivation & Strategy tab, benefit rail and Playwright | #3163 |
| ARCH-MODEL | M3 — Strategy skill, console and model binding | P4.M3.3 | C-U6 bind published model to campaigns, benefits and strategy sets with live authoring, mirror and binding check | #3164 |
| ARCH-BIZ | M1 — Phase B business layer and strategy artefacts authored | P5.M1.1 | adopt the Phase B Business layer in C-U9/C-U6 with new roles, RACI and bound views (P-BA-01/02/03/04/08) | #3111 |
| ARCH-BIZ | M1 — Phase B business layer and strategy artefacts authored | P5.M1.2 | extend the profile with the plateau kind and transition/Implementation & Migration elements (Table B #7) | #3115 |
| ARCH-BIZ | M1 — Phase B business layer and strategy artefacts authored | P5.M1.3 | author the adopted Table C strategy artefacts — BMC, three-horizon, SWOT/Balanced Scorecard, workshop sequence, Enterprise Continuum and industry templates | #3116 |
| ARCH-BIZ | M1 — Phase B business layer and strategy artefacts authored | P5.M1.4 | author the OUT catalogue, keep both OUT-04 goal edges and run the source-grounded edge pass (GAP-06/GAP-08) | #3119 |
| ARCH-BIZ | M1 — Phase B business layer and strategy artefacts authored | P5.M1.5 | author the architecture KPI set, capability heat-map criteria and Goal/Objective/Service view (P-BA-05) | #3121 |
| ARCH-BIZ | M2 — Live ADM gate enforced and T9 closure findings delivered | P5.M2.1 | apply the ADM phase gate and Preliminary approval on the programme's architecture-governed projects | #3137 |
| ARCH-BIZ | M2 — Live ADM gate enforced and T9 closure findings delivered | P5.M2.2 | T9 board and contracts owns the four P1 findings v1-p81-4, v1-p81-5, v1-w2a-3 and v1-w2a-4 | #3067 |

## 4. Issue coverage

**Mapped** — 28 work packages name 29 distinct issues in `meta.issues` (one primary per WP; #3158 is the second issue on P2.M1.1) [Q7][Q9]: #3067, #3111, #3115, #3116, #3117, #3119, #3120, #3121, #3137, #3146, #3147, #3148, #3149, #3150, #3151, #3152, #3153, #3154, #3155, #3156, #3157, #3158, #3159, #3160, #3161, #3162, #3163, #3164, #3165. Every one of the 28 open T9 architecture-buildout unit issues named in the assignment maps to a work package; #3067 maps to P5.M2.2 (NOT a gap); #3158 (open, `status:blocked`, title "absorbed by #3146") maps to P2.M1.1 [Q10]. GitHub state 2026-12-21 [Q10]: #3148 and #3149 are CLOSED; the other 27 mapped issues are OPEN (`status:claimed`/`status:blocked`/`status:ready`).

**Not mapped (gap list)** — no WBS node meta names these (regex query for 3182/3183/3184/3185/3186 returned 0 rows) [Q9][Q10]:
- #3182 OPEN, `unit,status:blocked,T9` — re-author PF-1 v5 principles output page and re-verify v5 receipt
- #3183 OPEN, `unit,status:blocked,T9` — seed PF-1 v5 decision (D100) into the live decision register / pack
- #3185 OPEN, `unit,status:ready,T9` — Phase-G compliance-review coverage gap (G-07, PT-2)
- #3186 OPEN, `unit,status:needs-human,T9` — benefit baselines BL-01…BL-05 or owner disposition (G-06, PT-1)
- #3184 OPEN, `unit,status:needs-human,T9` — authorise tranche 17 and activate the five projects (section 5)
- #3176 OPEN, `T9,programme,rollup` — tracking rollup, not a delivery unit [Q10][Q11]

## 5. Open human prerequisite — #3184

- State: OPEN; labels `unit`, `status:needs-human`, `T9`; 0 comments [Q10][Q11].
- What it blocks: tranche 17 is `planned` (no authorisation review), the five projects are `draft` with `meta.start_reason: project_not_active` and `start_state: pending` [Q2][Q3], so none of the 11 milestones / 28 work packages can start; `projects.activate` refuses while the tranche is not authorised [Q11].
- Owns: P1 authorise tranche 17 via governed `tranches.review`; P2 activate the five projects via `projects.activate`; scenarios `T17ACT.1`–`T17ACT.3`; harness `scripts/ci/tests/tranche17_activation.sh` is "to create" and absent in this worktree [Q11][Q13].
- Needs an owner/Board decision and a distinct approver at the `tranches.review` gate; no approval exists (0 `programme_tranche_review` rows for tranche 17 or 16) [Q2][Q11].

## 6. What remains to establish / activate

Done (verified live 2026-12-21): programme row; tranche 17 row (`planned`, v1); five projects (`draft`) each with a tranche-17 membership row; 11 milestones and 28 work packages parented to them with `meta.issues` / `primary_issue` / `verify_scenarios`.

Not done:
1. Tranche 17 authorisation — `authorised_at` and `authorisation_review_id` null, 0 reviews [Q2].
2. Project activation — all five `draft` with `project_not_active` [Q3].
3. Project-brief outputs — 0 documents, 0 artefacts, 0 deliverables, 0 baselines per project [Q8].
4. Gap units #3182/#3183/#3185/#3186 attached to no work package [Q9].

Exact next live acts (governed path per #3184, owner-decided) [Q11]:
1. `tranches.review` with decision `continue` on preceding tranche 16 (`01a249bc-72eb-7056-b6d7-b7f0cfcdfbe6`), with resolved typed evidence and a published `tranche-review` document, approved at the `tranches.review` gate by a distinct approver -> tranche 17 reads `authorised` with `authorised_at` and `authorisation_review_id` set (T17ACT.1). Never use the repair path without a real approved review (#3184 open question 2).
2. `projects.activate` for each of ARCH-PRELIM, ARCH-PRINCIPLES, ARCH-DATA, ARCH-MODEL, ARCH-BIZ after authorisation -> all five `active`, no `project_not_active`; WBS read-back unchanged 11/28 (T17ACT.2–T17ACT.3).
3. Delivery harness `scripts/ci/tests/tranche17_activation.sh` (to create) and one PR closing #3184.
Owner: #3184 (`status:needs-human`) — owner decision and distinct approver; not a session act.

## Evidence

- [Q1] `select id,tenant_id,name,status,owner_user_id,version,created_at,updated_at from programme where id='01a1d039-0d24-7d16-ae52-4841e96ccfac'`; tenant lookup `select id,slug,name from tenant where id='01a1cf6d-23af-7e0e-8b07-89c8f06bafb4'`
- [Q2] `select ... from programme_tranche where id='01a29281-cf55-7e8a-82bb-903f1b6a28e5' or number in (16,17)`; review query on numbers 16/17 (0 rows); latest-5 tranches query
- [Q3] `select id,key,name,status,tranche_id,...,meta::text from project where id in (<five ids>)`; [Q4] `select * from project_tranche_membership where tranche_id='01a29281-cf55-7e8a-82bb-903f1b6a28e5'` (5 rows)
- [Q5] `select p.key,w.kind,count(*) from wbs_node w join project p on p.id=w.project_id where p.id in (<five>) group by p.key,w.kind`; [Q6] `select ... from wbs_node m ... where m.kind='milestone' order by p.key,m.position`
- [Q7] `select ... from wbs_node w ... where w.kind='work_package' order by p.key,pm.position,w.position`
- [Q8] per-project counts of `document`, `architecture_artifact`, `project_deliverable`, `project_baseline` (all 0); document title search returned 3 docs, none on the five ARCH projects
- [Q9] distinct `meta->'issues'` over the 28 work packages (29 issues); `meta::text ~ '(3182|3183|3184|3185|3186)'` count 0; [Q10] `gh issue view <n> --json number,state,labels,title` for 35 issues; `gh issue list --state open --label T9`
- [Q11] `gh issue view 3184 --json body,comments`; `gh issue view 3176 --json body`
- [Q12] unparented work-package query (0 rows); non-empty `verify_scenarios`/`primary_issue` count (28/28); [Q13] `ls scripts/ci/tests/tranche17_activation.sh` -> No such file or directory
