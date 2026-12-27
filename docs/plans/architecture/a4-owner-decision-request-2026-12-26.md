---
document: architecture/a4-owner-decision-request
version: 1
status: draft — owner answers recorded 2026-12-27; acceptance unsigned
owner: programme-owner (signs)
prepared_by: A4 delivery session (issue #3814)
review_date: 2026-12-26
category: programme-governance
programme: conveyor buildout
rationale: the owner acceptance and the 27 pending owner decisions blocking the A4 re-baseline, with the exact thing each decision blocks and the signature block only the owner signs.
---

# A4 owner decision request — accept the 2026-12-26 re-baseline and decide the 27 pending decisions

This document is the **unsigned** request to the programme owner for the A4 acceptance of the
re-baseline (Phase A, unit A4 of the approved 2026-12-25 remediation plan). It is prepared by a
session; **no acceptance, decision, `owner`, `approved_by` or `SRO` value has been recorded**. The
owner signs a published `decision` document; that document is the `--decision-ref` the recorder
(`scripts/programme-rebaseline-record.py`) requires before it writes anything.

## 1. What the owner is asked to accept

1. The **A1 owner-direction register** (`docs/plans/owner-direction-register-2026-12-26.md`, 48
   rows, 32 record-derived dispositions and 16 queued owner-confirmation rows).
2. The **A2 architecture truth pass and machine-checked trace matrix**
   (`docs/plans/architecture/a2-trace-matrix.json`): 22 capabilities, 22 requirements, 80
   projects, 138 canonical owners, 14 benefit records, 40 trace rows, 0 orphan requirement, 0
   orphan output, 0 orphan benefit, 0 orphan project, 0 duplicate owner.
3. The **A3 re-derived plan** (`docs/plans/architecture/a3-remediation-plan.json` on main via
   PR #3810, issue #3807, A3 head `1d9fc83cd003`): 80 projects re-baselined; 203 dependency edges typed
   `needs`, acyclic, 0 inversions against the topological tranche order of 14 tranches 0–13; the
   WBS skeleton (160 phases, 294 work packages, 80 deliverables, 3,155 `needs` edges); 9 orphan
   WBS phases dispositioned; 3 untranched snapshot rows dispositioned archive-in-A4.
4. The **change control record CR-A4-01** (wording in the dossier
   `docs/plans/architecture/a4-acceptance-dossier.md` §3): re-record the management, governance
   and boundary programme baselines, the 14-tranche plan (old rows 14–17 as superseded history),
   the 80 architecture contract requests, the WBS skeleton and the 80 scope baselines; and
   authorise **tranche 0 only** on the accepted baseline.

Independent verification of A1–A3 was performed fresh for A4 and is recorded in
`docs/evidence/architecture/a4-verification-2026-12-26.json`: all five harnesses exit 0 at the
A3 head (`check-architecture-trace.py --check`, `check-remediation-plan.py --check`,
`remediation_plan.sh all`, `architecture_trace_matrix.sh all`, `owner_direction_register.sh all`).

## 2. The 27 pending owner decisions

Each row names exactly what the decision blocks in the re-baselined plan. The owner answered
each (confirm or change) on 2026-12-27 — the answers are recorded in §3; a session never
answers for the owner.

| Decision | Topic | Question the owner answers | Blocks |
|---|---|---|---|
| `OD-01` | GEMBA-WALK | whether the Gemba Walk stays programme scope (registered and closed but unproven; no capability trace) | blocks projects GEMBA-WALK in tranche(s) 0; projects: GEMBA-WALK; tranches: 0; skeleton nodes: 2 |
| `OD-14` | M2 | whether M2 stays paused until M3 opens (owner decision D4) and its capability mapping | M2 is a prerequisite of M3, M4, M5A, M5B, M5C, M6, M7, M8, W1; blocks projects M2, M3, M4, M5A, M5B, M5C, M6, M7, M8, W1 in tranche(s) 1, 2, 3, 6; projects: M2, M3, M4, M5A, M5B, M5C, M6, M7, M8, W1; tranches: 1, 2, 3, 6; skeleton nodes: 20 |
| `OD-22` | M6 | whether M6 stays paused until a measured case (owner decision D4) | blocks projects M6 in tranche(s) 3; projects: M6; tranches: 3; skeleton nodes: 2 |
| `OD-27` | ARCH-* placement | how the five ARCH projects are placed in the re-derived tranche order (they are the architecture capability itself; the architecture baseline precedes delivery) | blocks projects ARCH-BIZ, ARCH-DATA, ARCH-MODEL, ARCH-PRELIM, ARCH-PRINCIPLES in tranche(s) 0; projects: ARCH-BIZ, ARCH-DATA, ARCH-MODEL, ARCH-PRELIM, ARCH-PRINCIPLES; tranches: 0; skeleton nodes: 10 |
| `OD-33` | SAFe 6.0 conformance | whether SAFe 6.0 conformance is programme scope now, and under which project | blocks projects T10 in tranche(s) 4; projects: T10; tranches: 4; skeleton nodes: 2 |
| `OD-34` | research capability | the research capability: a new capability in the catalogue, or part of an existing one | blocks no programme project in the dependency graph |
| `OD-35` | Strategy contract | the Strategy contract: fold into M8/C-18 or a new requirement | blocks projects M8 in tranche(s) 3; projects: M8; tranches: 3; skeleton nodes: 2 |
| `OD-36` | HR staffing contract | the HR staffing contract: a new capability, or part of organisation governance | blocks no programme project in the dependency graph |
| `OD-37` | conversation surface | the conversation surface and principal presence: a new project, or fold into the GEMBA-WALK / T18 scope | blocks no programme project in the dependency graph |
| `OD-38` | prompt-parts loop | the prompt-parts loop: part of C-04 (work-package completion), or its own project | blocks no programme project in the dependency graph |
| `OD-39` | marketing/GTM core | the marketing/GTM core: fold into M4/C-10 or its own requirement | blocks no programme project in the dependency graph |
| `OD-40` | architecture companion items | the architecture companion items: register them, or retire them | blocks no programme project in the dependency graph |
| `OD-41` | conveyor replaces fr/n8n/kanban/w2v | record the 2026-11-17 rule (conveyor replaces fr, n8n, kanban, w2v) as a scope decision | blocks no programme project in the dependency graph |
| `OD-42` | MinIO retirement | confirm the MinIO retirement decision and its scope removal | blocks no programme project in the dependency graph |
| `OD-43` | tenant-only licences | record the 2026-12-14 tenant-only licence ruling; confirm its capability mapping | blocks projects T11 in tranche(s) 1; projects: T11; tranches: 1; skeleton nodes: 2 |
| `OD-44` | MCP grant surface | record the 2026-12-23 MCP grant-surface ruling | blocks projects A1 in tranche(s) 4; projects: A1; tranches: 4; skeleton nodes: 2 |
| `DEC-M3-DEFERRAL` | M3 deferral | whether M3 opens: capability C-11 is DEFERRED until M3 opens, and M6 and M7 need M3 | M3 deferral blocks C-11 and the M6/M7 prerequisites; blocks projects M3, M6, M7 in tranche(s) 2, 3; projects: M3, M6, M7; tranches: 2, 3; skeleton nodes: 6 |
| `DEC-M7` | M7 | the disposition of M7 (w2v cutover and decommission; draft project) | blocks projects M7 in tranche(s) 3; projects: M7; tranches: 3; skeleton nodes: 2 |
| `DEC-W1` | W1 | the disposition of W1 (web presence; active project with no built output) | blocks projects W1 in tranche(s) 6; projects: W1; tranches: 6; skeleton nodes: 2 |
| `DEC-ASSET` | ASSET | the disposition of ASSET (asset-authoring register; active project with no built output) | blocks projects ASSET in tranche(s) 6; projects: ASSET; tranches: 6; skeleton nodes: 2 |
| `DEC-ORPHAN-WBS` | orphan WBS project | whether the 9 orphan WBS phases are re-homed to an owning project or cancelled (the owning project id is absent from the 83 projects) | blocks the disposition of the 9 orphan WBS phases under project id 01a261bc-c5c6-7f96-a596-26dae0a56d1c (A3 records cancel-pending-owner; the skeleton carries none of them); skeleton nodes: 9 |
| `DEC-PROBES` | probes | whether the 3 untranched snapshot rows (BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING, OPENPLANNER-V2-DEMO-PACKAGE-ASSE, PROCESS-FLOW-PROBE-2026-12-24) are archived or registered | blocks the A4 archive disposition of the 3 untranched snapshot rows: BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING, OPENPLANNER-V2-DEMO-PACKAGE-ASSE, PROCESS-FLOW-PROBE-2026-12-24 |
| `ADR-0043-1` | GitHub Project topology | one Projects v2 board per conveyor project (recommended) or one programme board with a Project field | blocks the delivery-lineage projection and the work-package/task mapping in the Phase B scope baselines (ADR 0043 decision 1) |
| `ADR-0043-2` | anchor issue | required work-package anchor issue (recommended; carries claim, task nesting and Closes) or the PR alone as the work package | blocks the delivery-lineage projection and the work-package/task mapping in the Phase B scope baselines (ADR 0043 decision 2) |
| `ADR-0043-3` | branch convention | wp/<project-key>-<wp8>-<slug> (recommended) or keep issue/<anchor>-<slug> | blocks the delivery-lineage projection and the work-package/task mapping in the Phase B scope baselines (ADR 0043 decision 3) |
| `ADR-0043-4` | GitHub Projects v2 write route | GitHub App organisation Projects permission or a human-maintained board (pure projection now; live sync deferred) | blocks the delivery-lineage projection and the work-package/task mapping in the Phase B scope baselines (ADR 0043 decision 4) |
| `ADR-0043-5` | merge-queue ruleset and ADR adoption | whether the merge-queue ruleset moves from ALLGREEN/build-3 to HEADGREEN/build-1 as part of the A4 re-baseline, and who signs the ADR adoption | blocks the delivery-lineage projection and the work-package/task mapping in the Phase B scope baselines (ADR 0043 decision 5) |

## 3. Acceptance wording the owner signs

The owner's acceptance is recorded as a published `decision` document (category `decision`)
containing the following statement, with the owner's own signature and date:

> **Programme baseline acceptance — 2026-12-26 re-baseline.** I accept the A1–A3 re-baseline
> (the owner-direction register, the A2 truth pass and trace matrix, and the A3 re-derived plan,
> 14-tranche topological sequence and WBS skeleton) as the conveyor buildout programme baseline
> under change control CR-A4-01. I confirm the dispositions of the owner-direction register and
> the owner decisions listed below. I authorise the governed recording of the re-baseline and
> the authorisation of the re-baselined tranche 0 on that accepted baseline only. I understand
> that the management, governance and boundary programme baselines are taken and approved by a
> distinct approver, and that no engine gap is waived: a pending decision keeps its dependent
> project(s) and tranche(s) blocked until I decide it.

Decision answers (confirm / change, one line per decision) — **answered by the owner on
2026-12-27** (interview record; the acceptance signature below is still unsigned):

| Decision | Owner answer |
|---|---|
| `OD-01` | Keep GEMBA-WALK in scope, tranche 0 — the Bevy game UI is far in development (mostly Codex, cinematic-walk worktree, merged); map to C-04, benefit B8-LIVE-GEMBA |
| `OD-14` | Confirm M2 in tranche 1 (C-02) — unblocks M2 and its nine dependants |
| `OD-22` | Resume M6 in tranche 3 — rebuild in the conveyor Rust fabric; CRM/ERP concepts exist; merqi M1–M* work soon |
| `OD-27` | Confirm the five ARCH-* projects in tranche 0 |
| `OD-33` | Keep SAFe 6.0 conformance under T10, tranche 4 |
| `OD-34` | New capability C-23 (research) |
| `OD-35` | Fold the Strategy contract into M8 / C-18 |
| `OD-36` | New capability C-24 (HR staffing) |
| `OD-37` | Fold the conversation surface and principal presence into GEMBA-WALK |
| `OD-38` | Own project under C-04 (prompt-parts loop) |
| `OD-39` | Fold the marketing/GTM core into M4 / C-10 |
| `OD-40` | Register all architecture companion items |
| `OD-41` | Record the 2026-11-17 ruling as an in-tree scope decision (C-16, C-17) |
| `OD-42` | No retirement — keep MinIO in scope (needed for conveyor now and in the future) |
| `OD-43` | Record the tenant-only licence ruling; map to T11 / C-07 |
| `OD-44` | Confirm the broad MCP grant surface (narrowing declined) |
| `DEC-M3-DEFERRAL` | Open M3 now — needs its own design/requirements session; the previous sales implementation is not a good example and is to be re-architected |
| `DEC-M7` | Narrow M7 to non-render (video/render retirement deferred until M5V proves parity) |
| `DEC-W1` | Build W1 in tranche 6 |
| `DEC-ASSET` | Build ASSET in tranche 6 |
| `DEC-ORPHAN-WBS` | Re-home the 9 orphan phases to an owning project |
| `DEC-PROBES` | Register the 3 untranched snapshot rows as projects |
| `ADR-0043-1` | One Projects v2 board per conveyor project |
| `ADR-0043-2` | Required work-package anchor issue (label work-package, wp:<uuid>) |
| `ADR-0043-3` | `wp/<project-key>-<wp8>-<slug>` branch convention |
| `ADR-0043-4` | GitHub App organisation Projects permission — owner updated the app permissions 2026-12-27; verified `organization_projects: admin`, `repository_projects: write`; pure projection now, live sync deferred |
| `ADR-0043-5` | Move the merge-queue ruleset to HEADGREEN/build-1 at the A4 re-baseline; the Claude architect agent signs the ADR 0043 adoption |

## 4. Signature block — UNSIGNED

| Field | Value |
|---|---|
| Owner (name) | ______________________________ |
| Owner signature | ______________________________ |
| Date | ______________________________ |
| Decision document id | to be created as a published `decision` document |

**Status: unsigned.** The 27 decision answers in §3 were recorded from the owner interview on
2026-12-27; the acceptance itself is not signed and no `owner`, no `approved_by` and no `SRO` is
recorded. A session that needs `--decision-ref UUID` waits until the owner has signed and the
document is published.

## 5. What each answer changes

- A confirmed decision lets the dependent project(s) and tranche(s) in the table proceed in the
  A4 recording; a changed or deferred decision keeps them blocked and the recorder reports the
  block.
- Recorded owner answers (2026-12-27) that change an A3-recorded disposition or need a follow-on:
  - `OD-34` research → new capability **C-23**; `OD-36` HR staffing → new capability **C-24**
    (the two new catalogue rows).
  - `OD-37` conversation surface → folded into GEMBA-WALK (no new project); `OD-38` prompt-parts
    loop → its own project under C-04; `OD-40` all architecture companion items registered.
  - `OD-41` the 2026-11-17 conveyor-replaces-fr/n8n/kanban/w2v ruling is recorded in-tree (C-16,
    C-17); `OD-43` tenant-only licences recorded in-tree, mapped to T11 / C-07.
  - `OD-42` **reverses** the A3-recorded `retire` disposition: MinIO stays in scope (no
    retirement — needed for conveyor now and in the future).
  - `DEC-M3-DEFERRAL` M3 opens now (C-11 active); M3 needs its own design/requirements session
    and the previous sales implementation is to be re-architected.
  - `DEC-M7` M7 narrowed to non-render (video/render retirement deferred until M5V proves parity).
  - `DEC-ORPHAN-WBS` the 9 orphan phases are re-homed (owning project to be named);
    `DEC-PROBES` the 3 untranched snapshot rows are registered as projects (tranche, WBS and
    owner to be assigned).
  - `ADR-0043-4` GitHub App organisation Projects permission — the owner updated the
    `nonagenticai-claude` app permissions on 2026-12-27 (verified `organization_projects: admin`,
    `repository_projects: write`); pure projection now, live sync deferred.
  - `ADR-0043-5` merge-queue ruleset to HEADGREEN/build-1 at the A4 re-baseline; the Claude
    architect agent signs the ADR 0043 adoption.
- The two link gaps that need a named field are not owner decisions of the 27 but owner/BCM
  inputs: seed **B8** needs a live benefit profile (the live B8 profile is GEMBA-WALK's, relabelled
  B8-LIVE-GEMBA) with baseline/target/method and owner job ids, and **B1** needs its single
  `project_id` chosen between T2 and T18; **B8-LIVE-GEMBA**'s link to `01a21bf7-a565` needs its
  capability_ref, operational_outcome and strategic_objective.
