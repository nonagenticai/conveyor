---
document: architecture/a4-acceptance
version: 1
status: draft — prepared for the owner; acceptance UNSIGNED
owner: programme-owner (signs)
prepared_by: A4 delivery session (issue #3814), independent of the A1–A3 authors
reviewer: Board
review_date: 2026-12-26
category: architecture-analysis
related_project: P0, T9
rationale: the A4 acceptance dossier — fresh independent verification of A1–A3, the known non-blocking findings, the exact change-control record (CR-A4-01 and the baselines re-recorded) and the unsigned owner acceptance form — so the re-baseline is recorded through governed actions and tranche 0 is authorised only on the human-signed accepted baseline.
---

# A4 acceptance dossier — accept and record the 2026-12-26 re-baseline

Phase A, unit **A4** of the approved 2026-12-25 remediation plan: *Accept and record the
re-baseline (Board/owner, distinct approver)*. This dossier is the **preparation**: the
independent verification of A1–A3, the change-control record and the acceptance form. **It is
unsigned.** The owner has not accepted the re-baseline and has not decided the 27 pending owner
decisions. No `owner`, `approved_by`, `SRO` or approval row is written by this unit.

**Inputs verified (measured 2026-12-26):**

| Source | Ref |
|---|---|
| A1 owner-direction register | `docs/plans/owner-direction-register-2026-12-26.md` at `origin/main@b8db0b8b0d` (blob `8a72e53b8f29e0109fe61e04daf825c0efa99c1e`) |
| A2 trace matrix, truth pass, findings register | `docs/plans/architecture/a2-trace-matrix.json` (blob `7641dde3145da82b37506eb7449bf307053a2bc7`), `a2-truth-pass-2026-12-26.md`, `a2-findings-register.md` at `origin/main@b8db0b8b0d` |
| A3 plan, plan document, snapshot extract | `docs/plans/architecture/a3-remediation-plan.json` (blob `bdad8dcdf359446a5c8b6b27404083d48a2375d6`), `a3-rebaseline-2026-12-26.md`, `docs/evidence/architecture/a3-snapshot-input-2026-12-25.json` at `origin/main@9657884d89` (A3 landed via PR #3810, issue #3807; at A3 head `1d9fc83cd003c9947c63ea8bc1e4bdf78b3fd94a`) |
| Machine-readable verification evidence | `docs/evidence/architecture/a4-verification-2026-12-26.json` |
| Dry-run recording plan (generated from the A3 plan JSON) | `docs/evidence/architecture/a4-recording-plan-2026-12-26.json` |

## 1. Independent verification of A1–A3 (fresh verifier)

A fresh session — independent of the A1, A2 and A3 authors — ran the A1/A2/A3 machine checks and
recomputed the invariants from the committed artefacts at the A3 head `1d9fc83cd003` (in a
detached worktree so the lane branches were untouched); the A3 artefacts are now on main
(`origin/main@9657884d89`, PR #3810) and the A4REC.6 harness cross-checks the committed
27-decision fixture against the plan on main.

| Command | Exit | Result |
|---|---:|---|
| `python3 -I scripts/check-architecture-trace.py --check` | 0 | `ok: trace matrix clean — 22 capabilities (22 owners), 22 requirements, 80 projects, 14 benefit records, 138 owners, 40 trace rows, 0 orphan requirement, 0 orphan output, 0 orphan benefit, 0 orphan project, 0 duplicate owner` |
| `python3 -I scripts/check-remediation-plan.py --check` | 0 | `ok: remediation plan clean — 80 projects re-baselined, 203 typed needs edges, 0 inversion, 0 untyped edge, 0 cycle, 0 orphan phase, 0 project without work package, 294 work packages, 14 tranches` |
| `bash scripts/ci/tests/remediation_plan.sh all` | 0 | `ok: REPLAN.1` … `REPLAN.7` (7 of 7) |
| `bash scripts/ci/tests/architecture_trace_matrix.sh all` | 0 | `ok: ARCHTRACE.1` … `ARCHTRACE.7`, `A2FIX.1` … `A2FIX.4` (11 of 11) |
| `bash scripts/ci/tests/owner_direction_register.sh all` | 0 | `ok: ODR.1` … `ODR.6` (6 of 6) |

> The command results above are the historical 2026-12-26 verification at the A3 head
> `1d9fc83cd003`; §8 records the 2026-12-29 remeasurement on `origin/main` (86 projects, 579 WBS
> nodes, 321 work packages, 24 capabilities and 42 trace rows) and the current checker output.

Independent recomputation over the artefacts (not only the checkers):

- **Trace completeness:** 40 trace rows covering 22 requirements and 22 capabilities; 0 orphan
  requirements, 0 orphan outputs, 0 orphan benefits, 0 orphan projects; every capability maps to
  at least one project; the A1 register has 48 rows with 16 owner-confirmation rows derived from
  the record (32 record-derived). (2026-12-29 remeasurement in §8: 42 trace rows covering 24
  requirements and 24 capabilities.)
- **Edge validity:** all 203 project dependency edges carry kind `needs`; the tranche sequence is
  their topological order — 0 inversions, 0 same-tranche edges, 0 cycles (depth-first search);
  the 3 claimed-status violation clusters (8 edges) of the 2026-12-25 snapshot are gone by
  construction. The WBS skeleton carries 3,155 `needs` edges; at the 2026-12-26 A3 head these
  were across 534 nodes (160 phases, 294 work packages, 80 deliverables), 0 orphan phases and 0
  projects without a work package. The 2026-12-29 remeasurement in §8 carries 579 nodes (172
  phases, 321 work packages, 86 deliverables) and 3,155 edges.
- **No duplicate owner:** 138 owner subjects each carry exactly one canonical owner project (44
  application services, 17 business services, 6 application components, 9 technology nodes, 12
  data objects, 5 external systems, 13 data contexts, 20 technology standards, 12 interfaces);
  22 capabilities each have one canonical owner (2026-12-29 remeasurement in §8: 24 capabilities,
  24 capability owners).
- **Benefit baselines:** 14 benefit records, each with a measured pre-transition baseline (13
  measured; seed **B8** unmeasured — 11 of the 12 seed benefits measured, only seed B8
  unmeasured, while the live GEMBA-WALK profile is measured). The A2 benefit map re-links the
  seed's prose outputs to WBS node ids; 0 benefit projects without a deliverable.
- **Owner decisions:** A3 recorded 27 decisions `pending-owner` at the 2026-12-26 verification;
  the owner answered all 27 on 2026-12-27 (recorded `decided` in the A3 plan, the register §3 and
  `owner-decisions-2026-12-27.md`); the 3 untranched snapshot rows are registered as projects and
  the 9 orphan WBS phases are re-homed to M5V by the 2026-12-27 decisions (owner-confirmed). The
  A3 plan's `owner_decisions` now carries 28 entries: those 27 plus OD-49 (REMED — Programme
  remediation, decided 2026-12-27; §8). Since 2026-12-31 it carries 29, with OD-50 (§9).

**Verdict: PASS** on the A1–A3 verification, with the known findings in §2 and the open owner
acts of §5. No blocking defect was found in A1–A3.

## 2. Known non-blocking findings

From `docs/plans/architecture/a2-findings-register.md` (24 findings, all closed,
closed-routed-A3, closed-routed-A4 or owner-pending; parsed in the evidence JSON
`known_findings`). The findings that touch the A4 record, all non-blocking for acceptance and
routed to acts:

| Finding | Severity | What it requires in A4 |
|---|---|---|
| A2-F-03 | P1 | B1's live benefit profile has no `project_id`; the trace matrix links T2 and T18, so the owner/BCM names the single project (gap `benefit-project-unresolved-B1`) |
| A2-F-04 | P1 | the live B8 profile is the GEMBA-WALK benefit: A4 re-labels it `B8-LIVE-GEMBA`; the seed B8 (M3/M4) has no live profile and needs `benefits.create` with owner job ids (gap `benefit-profile-missing-B8`) |
| A2-F-05 | P2 | exclude the mis-filed B7 link to the T13 deliverable `01a20277-…` (planned `benefits.unlink`) |
| A2-F-07 | P2 | the open duplicate T13 deliverable `01a20279-…` is superseded by canonical `01a20277-…` |
| A2-F-10 | P2 | technology standards are namespaced `TECH-STD-01…20` (in-tree correction; the ADM standards ids follow) |
| A2-F-16 | P2 | the 3 untranched snapshot rows are routed to archive — blocked on the engine surface (`projects.archive` accepts only `closed`) and DEC-PROBES |
| A2-F-18 | P1 | the legacy benefit links name prose `output_ref`s, not WBS node ids; A4 unlinks them and creates the WBS-node links from the A3 benefit schedule (17 unlinks, 14 creates, 1 incomplete — see below) |
| A2-F-23 | P2 | the measured baselines stand (11 of 12 seed; B8 unmeasured); no baseline is re-claimed as post-transition |

The dry-run recording plan records 13 precise gaps (`docs/evidence/architecture/a4-recording-plan-2026-12-26.json`):

| Gap id | Kind | Blocks |
|---|---|---|
| `registry-tranches-reopen` | registry | `tranches.reopen` is not registered on main (PR #3780 / issue #3728); authorising tranche 0 |
| `surface-authorise-planned-genesis` | engine surface | after the U2 reset leaves tranche 0 `planned`, `reopen_tranche_tx` accepts only `closed`/`authorised` and `tranches.authorise` needs a `continue` review of tranche -1 — no governed action authorises a planned genesis tranche |
| `surface-archive-active-row` | engine surface | `projects.archive` accepts only `closed`; the 3 active untranched rows have no closure gate |
| `surface-wbs-dependency` | engine surface | no governed action creates WBS-to-WBS `needs` edges (3,155 edges) |
| `surface-programme-definition-jobs` | engine surface | no governed action records the 4 programme-definition jobs (`jobs.create` is an organisation catalogue position) |
| `prerequisite-charter-gate` | prerequisite | `projects.baseline` requires an approved `charter` gate per project |
| `prerequisite-work-package-card` | prerequisite | the 323 WBS work packages (294 at the 2026-12-26 A3 head; 321 on 2026-12-29, §8; §9) carry no `card_id`; `projects.baseline` requires one per work_package |
| `prerequisite-approval-distinct` | prerequisite | baseline gates and architecture contracts are approved only by a distinct approver |
| `prerequisite-tranche-change-ref` | prerequisite | `tranches.update baseline_ref` needs an approved change register item (`--change-ref`) |
| `prerequisite-owner-acceptance` | gate | the owner has not accepted the re-baseline; `--apply` refuses with zero writes until `--decision-ref` is a published decision document |
| `benefit-project-unresolved-B1` | prerequisite | B1 `project_id` chosen between T2 and T18 |
| `benefit-profile-missing-B8` | prerequisite | a live B8 profile from the owner/BCM (baseline/target/method and owner job ids) |
| `benefit-link-incomplete-B8-LIVE-GEMBA-01a21bf7` | prerequisite | B8-LIVE-GEMBA link fields (capability_ref, operational_outcome, strategic_objective) are empty in the trace matrix |

## 3. Change-control record — CR-A4-01

**Change request CR-A4-01** (the wording the owner approves with the acceptance):

> **Title:** Programme re-baseline accepted: record the A3 re-derived plan, sequence, architecture
> contracts, WBS skeleton and scope baselines.
> **Rationale:** the 2026-12-25 evidence audit found the programme record did not represent a
> proven baseline. A1 dispositioned every owner addition after the programme start, A2 verified
> the architecture truth and built the machine-checked trace matrix, A3 re-derived the plan, the
> typed topological tranche sequence and the WBS skeleton. This change requests the owner accept
> the re-baseline as the programme baseline and authorise its governed recording.
> **Scope:** record projects (tranche, ADM phase, output class, typed `needs` depends_on),
> tranches 0–13 re-baselined with rows 14–17 as superseded history, 86 architecture contract
> requests, the 86-project WBS skeleton, 86 scope baselines, benefit profile relabels and links,
> and authorise tranche 0 on the accepted baseline.

Counts remeasured 2026-12-29 in §8: 86 projects, 86 architecture contract requests, the 86-project
WBS skeleton (172 phases, 321 work packages, 86 deliverables) and 86 scope baselines. Counts
remeasured 2027-01-01 in §9: 87 projects, 87 architecture contract requests, the 87-project WBS
skeleton (174 phases, 323 work packages, 87 deliverables) and 87 scope baselines.

**Baselines re-recorded** (the record acts run through governed actions via
`scripts/programme-rebaseline-record.py` and `scripts/programme-record.py`; the programme
baselines are an **external precondition**, taken and approved by the owner/Board — the recorder
reads the approved baseline id in preflight and **never calls `programmes.baseline` or
`programmes.baseline_approve`**):

| Baseline / record | Governed acts | Note |
|---|---|---|
| Programme **management**, **governance** and **boundary** baselines | precondition, outside the recorder: `programmes.baseline` then `programmes.baseline_approve` (distinct approver) | the owner/Board approves; a session never does; the recorder reads the approved baseline and cites it on `tranches.update` |
| Programme definition — benefits and links | `benefits.update` (relabel the live GEMBA profile `B8-LIVE-GEMBA`; B-LOOP single-project id), `benefits.unlink` (15 legacy prose links, 1 mis-filed B7 link, 1 old GEMBA output), `benefits.link` (14 schedule links where the trace fields are complete) | programme-definition `jobs` stay seed-only (gap) |
| Projects (87) | `projects.programme_meta` (`tranche`, `adm_phase`, `output_class`, `depends_on`), `project_dependencies.create` kind `needs` (203 typed edges) | read-back per project |
| Tranches 0–13 (re-baselined) + 14–17 (superseded history) | `tranches.update` 0–13 (name, entry/exit criteria, and `baseline_ref` once `--change-ref` and the approved programme baseline exist), `tranches.retire` 14–17 with the superseded reason | recorded from `planned`; old reviews stay as history |
| Architecture contracts (87) | `architecture.contracts_request` per traced project (kind by ADM phase, mandatory artefacts, compliance gate); Board decision + `architecture.contracts_approve` by a distinct approver | requester never approves |
| WBS skeleton (174 phases, 323 work packages, 87 deliverables) and 87 scope baselines | `projects.baseline` kind=`scope` with the project's WBS (requires its approved charter gate and a `card_id` per work_package) | baseline gate approved by a distinct approver; WBS dependency edges are an engine gap |
| Untranched rows (3) | `projects.archive` — blocked on the engine surface (only `closed` accepted) | no doomed write; DEC-PROBES pending |
| Tranche 0 authorisation | `tranches.reopen` `to_state=authorised` under an approved `tranche.reopen` gate naming tranche 0, **only** after the owner's acceptance is recorded | blocked today by `registry-tranches-reopen` and `surface-authorise-planned-genesis` |

## 4. Owner acceptance form — UNSIGNED

The owner signs a published `decision` document carrying this form (the session does not sign;
the unsigned request text with the 27 decision rows is
`docs/plans/architecture/a4-owner-decision-request-2026-12-26.md`):

> **Programme baseline acceptance — 2026-12-26 re-baseline.** I accept the A1–A3 re-baseline
> (the owner-direction register, the A2 truth pass and trace matrix, and the A3 re-derived plan,
> 14-tranche topological sequence and WBS skeleton) as the conveyor buildout programme baseline
> under change control **CR-A4-01**. I confirm the dispositions of the owner-direction register
> and the 27 owner decisions listed in the owner decision request. I authorise the governed
> recording of the re-baseline and the authorisation of the re-baselined tranche 0 on that
> accepted baseline only. I understand that the management, governance and boundary programme
> baselines are taken and approved by a distinct approver, and that no engine gap is waived: a
> pending decision keeps its dependent projects and tranches blocked until I decide it.

| Field | Value |
|---|---|
| Owner (name) | ______________________________ |
| Owner signature | ______________________________ |
| Date | ______________________________ |
| Decision document id | to be created as a published `decision` document |

**Status: unsigned.** Acceptance is not recorded; the recorder refuses to write until a published
active `decision` document is supplied as `--decision-ref`.

## 5. The 27 owner decisions (decided 2026-12-27)

All 27 were decided by the owner on 2026-12-27 and are recorded `decided` in the A3 plan; each row
names what it blocks. Full wording and the answer table are in
`docs/plans/architecture/a4-owner-decision-request-2026-12-26.md` §3 and
`docs/plans/architecture/owner-decisions-2026-12-27.md`.

**Update 2026-12-27:** the owner's 27 answers are recorded in the request document §3 (the
acceptance signature remains unsigned; the recorder still waits for the published `decision`
document).

**Update 2026-12-29:** the A3 plan's `owner_decisions` now records 28 entries — the 27 answers
above plus `OD-49` (REMED — Programme remediation, tranche 0, capability C-04, 11 work packages,
decided 2026-12-27); see §8.

**Update 2026-12-31:** the A3 plan's `owner_decisions` now records 29 entries — the 28 above plus
`OD-50` (registration of 2013-THE-RESEARCHER-TOOL-SCHEMAS as its own project, tranche 0); see §9.

| Decision | Blocks |
|---|---|
| OD-01 | GEMBA-WALK in tranche 0 — whether the Gemba Walk stays programme scope |
| OD-14 | M2 stays paused until M3 opens; M2 is a prerequisite of M3, M4, M5A, M5B, M5C, M6, M7, M8, W1 (tranches 1, 2, 3, 6) |
| OD-22 | M6 in tranche 3 — whether M6 stays paused until a measured case |
| OD-27 | the five ARCH-* projects (ARCH-BIZ, ARCH-DATA, ARCH-MODEL, ARCH-PRELIM, ARCH-PRINCIPLES) placement in tranche 0 |
| OD-33 | T10 in tranche 4 — SAFe 6.0 conformance scope and project |
| OD-34 | no programme project in the dependency graph — research capability mapping |
| OD-35 | M8 in tranche 3 — Strategy contract fold or new requirement |
| OD-36 | no programme project in the dependency graph — HR staffing contract capability |
| OD-37 | no programme project in the dependency graph — conversation surface / principal presence |
| OD-38 | no programme project in the dependency graph — prompt-parts loop placement |
| OD-39 | no programme project in the dependency graph — marketing/GTM core placement |
| OD-40 | no programme project in the dependency graph — architecture companion items register or retire |
| OD-41 | no programme project in the dependency graph — conveyor replaces fr/n8n/kanban/w2v ruling |
| OD-42 | no programme project in the dependency graph — MinIO retirement confirmation |
| OD-43 | T11 in tranche 1 — tenant-only licences ruling and capability mapping |
| OD-44 | A1 in tranche 4 — MCP grant surface ruling |
| DEC-M3-DEFERRAL | M3, M6, M7 in tranches 2, 3 — M3 deferral and C-11 |
| DEC-M7 | M7 in tranche 3 |
| DEC-W1 | W1 in tranche 6 |
| DEC-ASSET | ASSET in tranche 6 |
| DEC-ORPHAN-WBS | disposition of the 9 orphan WBS phases under project id `01a261bc-c5c6-7f96-a596-26dae0a56d1c` (A3 records cancel-pending-owner) |
| DEC-PROBES | A4 archive disposition of the 3 untranched snapshot rows (BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING, OPENPLANNER-V2-DEMO-PACKAGE-ASSE, PROCESS-FLOW-PROBE-2026-12-24) |
| ADR-0043-1 | delivery-lineage projection and work-package/task mapping in the Phase B scope baselines (ADR 0043 decision 1) |
| ADR-0043-2 | delivery-lineage projection and work-package/task mapping (ADR 0043 decision 2) |
| ADR-0043-3 | delivery-lineage projection and work-package/task mapping (ADR 0043 decision 3) |
| ADR-0043-4 | delivery-lineage projection and work-package/task mapping (ADR 0043 decision 4) |
| ADR-0043-5 | delivery-lineage projection and work-package/task mapping (ADR 0043 decision 5) |

## 6. What is ready and what is blocked

- **Ready to apply after the owner signs:** the dossier, the dry-run-verified recorder, the
  offline harness (A4REC.1–7), the owner decision request and the runbook
  (`docs/plans/procedures/programme-rebaseline-record.md`).
- **Blocked on the owner:** the acceptance decision document (`--decision-ref`); the 27 owner
  decisions are answered (2026-12-27) and recorded (the A3 plan now carries 29 `owner_decisions`
  including OD-49 and OD-50; §9), but no record write happens before the acceptance is signed and
  published.
- **Blocked on merges:** PR #3780 (issue #3728) for `tranches.reopen`. (A3, PR #3810, is on
  main; PR #3804 for ADR 0043's decisions landed with #3800 — its 5 decisions are recorded decided
  2026-12-27.)
- **Blocked on the engine surface:** planned-genesis tranche-0 authorisation, archiving an active
  untranched row, WBS dependency edges, programme-definition jobs; and per-project charter gates
  and 323 work_package cards before scope baselines (§9).

## 7. Evidence

- `docs/evidence/architecture/a4-verification-2026-12-26.json` — machine-readable verification
  evidence (sources, commands, results, counts, benefit baselines, known findings, change
  control, unsigned acceptance, 27 owner decisions in the dated 2026-12-26 record; the 2026-12-29
  plan carries 28 `owner_decisions` including OD-49; §8).
- `docs/evidence/architecture/a4-recording-plan-2026-12-26.json` — the deterministic dry-run
  recording plan generated by `scripts/programme-rebaseline-record.py --dry-run` from the A3
  plan at head `1d9fc83cd003`.
- Harness: `bash scripts/ci/tests/programme_rebaseline_record.sh all` (A4REC.1–A4REC.7).

## 8. Addendum — 2026-12-29 remeasurement (D12 docs-drift)

On 2026-12-29 the A3 remediation plan (`docs/plans/architecture/a3-remediation-plan.json` on
`origin/main@8098254717`, blob `03dd800da7e4389e0a5a88224afe63891118a55d` before this addendum) was
remeasured after the 2026-12-27 owner decisions and the admission of the REMED — Programme
remediation project (`OD-49`). The historical 2026-12-26 command output in §1 is retained as the
dated A3-head verification; the current measurements are:

| Measure | 2026-12-29 value |
|---|---|
| Projects | 86 |
| WBS nodes | 579 (172 phases, 321 work packages, 86 deliverables) |
| WBS `needs` edges (`wbs_dependencies`) | 3,155 |
| Project dependency edges (`dependencies.edges`) | 203 (all `needs`) |
| Tranches | 14 |
| Owner decisions | 28 (27 answered 2026-12-27 + OD-49, decided 2026-12-27) |
| Capabilities / capability owners | 24 / 24 |
| Requirements | 24 |
| Trace rows | 42 |
| Benefit records | 14 |
| Owner subjects | 138 |

Counting command and result (recorded 2026-12-29):

```bash
python3 -I - <<'PY'
import collections, json
plan = json.load(open("docs/plans/architecture/a3-remediation-plan.json", encoding="utf-8"))
nodes = plan["wbs_nodes"]
print("projects", len(plan["projects"]))
print("wbs_nodes", len(nodes), dict(collections.Counter(n["kind"] for n in nodes)))
print("wbs_dependencies", len(plan["wbs_dependencies"]))
print("project_dependencies", len(plan["dependencies"]["edges"]))
print("tranches", len(plan["tranches"]))
print("owner_decisions", len(plan["owner_decisions"]))
PY
```

```text
projects 86
wbs_nodes 579 {'phase': 172, 'work_package': 321, 'deliverable': 86}
wbs_dependencies 3155
project_dependencies 203
tranches 14
owner_decisions 28
```

Checker results at the same snapshot (`python3 -I scripts/check-architecture-trace.py --check`
and `python3 -I scripts/check-remediation-plan.py --check`, both exit 0):

```text
ok: trace matrix clean — 24 capabilities (24 owners), 24 requirements, 86 projects, 14 benefit records, 138 owners, 42 trace rows, 0 orphan requirement, 0 orphan output, 0 orphan benefit, 0 orphan project, 0 duplicate owner
ok: remediation plan clean — 86 projects re-baselined, 203 typed needs edges, 0 inversion, 0 untyped edge, 0 cycle, 0 orphan phase, 0 project without work package, 321 work packages, 14 tranches
```

The current-state statements in §3 and §6 and the owner-decision sections §1 and §5 carry these
counts and point back to this addendum; the 2026-12-26 verification evidence JSON remains the
dated historical measurement.

## 9. Addendum — 2027-01-01 remeasurement (OD-50)

The registration of 2013-THE-RESEARCHER-TOOL-SCHEMAS (`OD-50`, decided 2026-12-31; change
`01a2cd45-e6cf-7106-b940-080b944d8b04`) adds one existing project to the A3 plan, the programme seed
and the trace matrix. §8 stays the dated 2026-12-29 measurement. The counting command of §8 now
prints:

```text
projects 87
wbs_nodes 584 {'phase': 174, 'work_package': 323, 'deliverable': 87}
wbs_dependencies 3155
project_dependencies 203
tranches 14
owner_decisions 29
```

In total 87 projects, 174 phases, 323 work packages and 87 deliverables. The project has no `needs`
prerequisite and no project needs it, so both dependency counts stay as they were. Capabilities (24),
requirements (24) and trace rows (42) do not change.
