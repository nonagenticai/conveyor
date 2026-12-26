---
document: architecture/a2-findings-register
version: 1
status: current
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: architecture-analysis
related_project: P0, T9
rationale: every inconsistency, duplicate, incompatible interface, orphan output or benefit, untraced project or duplicate owner found by the A2 architecture truth pass, with its disposition and closed status.
---

# A2 findings register — 2026-12-26

Phase A, unit A2 of the approved 2026-12-25 remediation plan. Every row is a finding the truth
pass measured against the baseline `origin/main@2546fb7273` and the 2026-12-25 design-pack
snapshot (`generated_at` 2026-12-25T10:10:40.957342+00:00). The machine check
(`scripts/check-architecture-trace.py --check`) refuses an orphan-class finding whose status is
not closed and refuses any row with a class or status outside the closed sets.

**Classes (closed set):** `inconsistency`, `duplicate`, `incompatible-interface`,
`orphan-output`, `orphan-benefit`, `orphan-requirement`, `untraced-project`, `stale-count`,
`missing-owner`, `untyped-dependency`, `owner-pending`.
**Statuses (closed set):** `closed` (resolved in-tree in this unit), `closed-routed-A3` (resolved
in the trace matrix; the re-derived plan records the follow-on), `closed-routed-A4` (resolved in
the trace matrix; the governed record write belongs to A4), `owner-pending` (recorded pending the
owner; no decision invented).
**Orphan classes** (must be closed at exit): `duplicate`, `incompatible-interface`,
`missing-owner`, `orphan-benefit`, `orphan-output`, `orphan-requirement`, `untraced-project`.

| ID | Class | Subject | Evidence | Disposition | Status | Severity |
|---|---|---|---|---|---|---|
| A2-F-01 | untraced-project | 37 of 75 seed projects absent from `capability-model.md` Delivered-by | measured parse of `capability-model.md` §2 against `seed/programme.json`: 38 project keys named, 37 absent including all S-series and T2/T4/T7/T12/T17/T19F | each seed project mapped to one primary capability in `a2-trace-matrix.json` `projects[].capability`; trace zero-orphan check passes | closed | P1 |
| A2-F-02 | untraced-project | 7 later-added projects untraced (A1 finding 1): GEMBA-WALK, CODING-DRILL, CONTENT, M0, M2, M7, WEBSITE-PROSPECTS | `owner-direction-register-2026-12-26.md` §4 item 1; measured against `seed/programme.json` | mapped C-04, C-09, C-12, C-01, C-02, C-09, C-10; the five ARCH-* projects mapped C-02/C-19/C-22/C-18/C-02 | closed | P1 |
| A2-F-03 | orphan-benefit | seed benefit profiles B1 and B7 carry `project_key: null` | `seed/programme-definition.json` benefits B1 and B7 rows | project keys resolved through links in the trace matrix (B1: T2, T18; B7: T19, T19F, T20); A4 records the field on the live profile | closed-routed-A4 | P1 |
| A2-F-04 | incompatible-interface | B8 reference collision: seed B8 (marketing/sales) vs live B8 (GEMBA-WALK enabling benefit) and live links M3/M4 attached to the GEMBA profile id `01a21af9-...` | `seed/programme-definition.json` B8; `docs/plans/benefits/README.md`; measured live `benefit_links` | trace matrix separates `B8` (seed, M3/M4) from `B8-LIVE-GEMBA` (GEMBA-WALK); one canonical meaning per record; A4 re-labels the live profile | closed-routed-A4 | P1 |
| A2-F-05 | incompatible-interface | B7 link `output_ref` `01a20277-8d10-702f-a975-4dd6469e7b1d` is the T13 tool-platform deliverable (inference ledger), mis-filed under B7 | measured WBS node lookup: `01a20277` is T13 deliverable "The tool platform..." | excluded from the B7 trace; B7 traces to T19/T19F/T20; A4 re-links or retires the live link | closed-routed-A4 | P2 |
| A2-F-06 | incompatible-interface | B7 link `output_ref` `01a26f28-ed8e-7c0e-a1d3-5f958eeecd58` is a T20 `work_package`, not a deliverable | measured WBS node kind `work_package` for T20 | retained as real output `wbs:01a26f28...` with kind `wbs_work_package`; A4 links the deliverable once T20 delivers | closed | P3 |
| A2-F-07 | duplicate | T13 declares two WBS deliverables with the same title (accepted `01a20277-...`, open `01a20279-...`) | measured `msp.json` `wbs_nodes` T13 | accepted `01a20277-...` is the canonical B2 output; the open duplicate is flagged for the A4 WBS cleanup | closed-routed-A4 | P2 |
| A2-F-08 | stale-count | published P0 outputs state the historical 48-project / 14-tranche / 7-profile baseline as current | `programme/p0/projects-dossier/...01a2757c.md`, `.../tranche-plan/...01a2757c.md`, `.../benefits-registry/...01a27588.md` | corrected in-tree to the measured 83 projects / 18 tranches / 13 benefit profiles (2026-12-25 snapshot) with the 2026-12-16 73/17/13 baseline noted as history; `programme/manifest.json` hashes updated | closed | P1 |
| A2-F-09 | stale-count | `capability-model.md` §5.3 states `campaign.*` (3) while `actions.json` has 27 and `service-catalogue.md` states 27 | counted `docs/design/data/actions.json`: 27 `campaign.*` actions | corrected to `campaign.*` (27) in `capability-model.md`; check reads `actions.json` | closed | P2 |
| A2-F-10 | duplicate | namespace collision: `capability-model.md` technology services TS-01…TS-09 vs `ADM-PHASES.md` §1.3 technology standards TS-01…TS-20 | both documents use the TS-nn prefix for different subjects | technology standards are namespaced `TECH-STD-01…TECH-STD-20` in the trace matrix owners; `capability-model.md` TS-nn stays the service namespace; A4 renames the ADM standards ids | closed-routed-A4 | P2 |
| A2-F-11 | stale-count | `ARCHITECTURE-VISION.md` and `ADM-PHASES.md` cite AP-01…AP-20 / 20 entries while PF-1 v5 is 33 entries AP-01…AP-33 | `docs/architecture/principles/catalogue.v5.json` entries = 33; #3146 | truth pass records the current namespace; the 2026-12-19 package remains dated history | closed | P2 |
| A2-F-12 | inconsistency | `capability-model.md` §2 delivered-by contradicts the measured record: C-10/C-11 list the paused M6, C-12 lists M5T and ASSET and claims website content, C-14 lists W1, C-08 omits M5T | `resource-gap-analysis.md` P1-02 and P2-05…P2-08; measured seed status of M6 (paused) | corrections applied in `capability-model.md` §2 (C-08 +M5T; C-10/C-11 −M6; C-12 −M5T/ASSET/website; C-14 −W1) | closed | P1 |
| A2-F-13 | inconsistency | capability owner-seat cells name project keys or generic roles, not a human seat | `resource-gap-analysis.md` P2-04; `capability-model.md` §2 seat column | seat cells normalised to human seats (R-H12 where the specific seat is named in the project plan) | closed | P2 |
| A2-F-14 | missing-owner | R-T05 laya serves no capability row and R-T09 entitlement is unattached for C-08/C-11/C-12 | `resource-gap-analysis.md` P1-02, P1-03; `capability-model.md` §4 rows | serving statements added in `capability-model.md` §4 prose (C-02/C-04/C-06/C-17 for laya; C-08/C-11/C-12 for R-T09) without touching the model-pinned assignment rows; owners map R-T05 to T2 and R-T09 to T11 | closed | P1 |
| A2-F-15 | inconsistency | `apps/media` (R-A04) was placed in the technology-service column of the service map | `resource-gap-analysis.md` P2-09; `capability-model.md` §5.3 rows AS-34/35/38/39 | R-A04 restated as the application-component provider on TS-08 in §5.3; owners map R-A04 to M5V with M5A/M5B/M5C supporting | closed | P2 |
| A2-F-16 | untraced-project | 8 snapshot-only rows beyond the 75 seed projects: five ARCH-* and three untranched rows (BLOG-B-023-..., OPENPLANNER-V2-DEMO-..., PROCESS-FLOW-PROBE-...) | measured snapshot `programme.json` keys minus `seed/programme.json` | five ARCH-* traced to C-02/C-19/C-22/C-18/C-02 with buildout outputs; the three untranched rows are non-programme snapshot rows routed to A4 archive | closed-routed-A4 | P2 |
| A2-F-17 | untyped-dependency | 28 of 203 `depends_on` edges are untyped (A1, ASSET, C1, C2, M-series, W1) | measured `seed/programme.json` meta.depends_on: 175 typed `needs`, 28 plain strings | recorded in the truth pass and routed to A3 (all edges typed, acyclic, topological = tranche order) | closed-routed-A3 | P2 |
| A2-F-18 | inconsistency | the 16 seed benefit links name prose output_ref/capability_ref, not resolvable ids | `seed/programme-definition.json` links | every link resolved in `a2-trace-matrix.json` to real outputs (WBS deliverable ids or `<KEY>:<category>`) and a capability/objective; A4 records the governed update | closed-routed-A4 | P1 |
| A2-F-19 | missing-owner | every service has 2–3 delivering projects named (e.g. AS-01 T1,T10; C-07 six) and no canonical owner | `service-catalogue.md` §7.1; `capability-model.md` §2 | owners map assigns exactly one canonical owner project per AS, BS, R-A, R-T, R-D, R-E, data context, interface and technology standard, with supporting projects named; duplicate owner check fails a second entry | closed | P1 |
| A2-F-20 | orphan-output | six benefit projects (M3, M4, W1, M5A, C1, A1) have no WBS deliverable node | measured `msp.json` `wbs_nodes`: 71 deliverables over 51 projects, none for these six | benefit links point at the projects' real declared outputs `<KEY>:<category>`; A3 WBS skeleton creates their deliverables | closed-routed-A3 | P2 |
| A2-F-21 | owner-pending | 16 A1 owner-confirmation rows are not confirmed by the owner | `owner-direction-register-2026-12-26.md` §3 (OD-01, 14, 22, 27, 33–44) | recorded as `pending-owner` in the truth pass and the trace matrix; no decision invented; 32 record-derived rows folded | owner-pending | P2 |
| A2-F-22 | inconsistency | architecture documents quote earlier snapshot counts (73/81 projects; 70 coverage rows) | `current-state.md` §2.2; `P0-programme-definition.md` progress note; measured 2026-12-25 snapshot 83 projects / 18 tranches / 13 benefits | truth pass records the measured 2026-12-26 baseline; `current-state.md` carries a dated reconciliation note | closed | P3 |
| A2-F-23 | stale-count | `docs/plans/benefits/*` describe the seed baselines as "not measured" while the live record holds measured baselines for 9 of 12 seed benefits | measured `msp.json` `benefit_profiles`: B1 0.15861, B2 18, B3 0, B4 0, B5 1, B6 28, B7 0, B9–B12 0; B8 marketing unmeasured | `docs/plans/benefits/benefits-map-2026-12-26.md` and the matrix record the measured baseline and the measured-before-transition assertion for each profile | closed | P2 |
| A2-F-24 | duplicate | T9 (TOGAF ADM capability) and the five ARCH-* projects (tranche 17 architecture buildout) both claim the architecture capability | `docs/plans/architecture-buildout/PROGRAMME.md`; `capability-model.md` §2 C-02/C-19/C-22/C-18 | canonical owner for C-02/C-19 stays T9; the five ARCH-* projects are contributing projects under tranche 17; owners map AS-06/AS-07/AS-15 to T9 | closed | P2 |
