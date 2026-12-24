---
document_id: "01a2757c-1e04-73b9-8ec2-b035bb3b49c6"
version: 1
title: "Inception analysis — T1 Plan spine"
project: "T1"
unit: "T1"
category: "inception-analysis"
published_at: "2026-12-14T17:02:24.763973+00:00"
---

# Inception analysis — T1 Plan spine

**Project:** T1 — Plan spine · **Track:** v2 · **Tranche:** 1 · **Plan:** `docs/SPEC_V2.md` §12
**Unit:** #72 (blocked by #46 and by P0; this analysis is dependency-shaping work, not a build claim)
**Measured at:** `main@cc88052`, 2026-11-16 · **Project row:** `active`, `meta.depends_on = ["T0", "P0"]`

## Current state

T1 is the plan spine: a project carries a frozen baseline, a controlled change request, a
recomputing WSJF score, an in-flight portfolio view, a dependency graph that refuses cycles, and the
MSP programme-definition rows that make a benefit a measurement record rather than prose. The
current repository has the scaffolding around those things but none of the spine itself.

| Capability | State today | Evidence |
|---|---|---|
| Programme and project aggregates | **Built.** `programme` and `project` exist; `project.programme_id` relates them; project status is `draft/active/paused/closed/archived`. | `migrations/0002_domain.sql:18` (`programme`), `:33` (`project`) |
| V1 outline tree | **Built, different shape.** `outline` and `outline_node` are the V1 requirements outline; they are not a WBS with WSJF inputs or acceptance-by-artefact. | `migrations/0007_requirements.sql:43,61` |
| Project actions | **Built.** create/get/update/close/execute; `projects.update` merges `meta` and preserves the seed-owned keys (`depends_on`, `plan_status`). | `crates/actions/src/board/projects.rs:75,410,434,476`; meta merge at `:558-588` |
| Programme gate | **Built on JSON, not edges.** `project.meta.depends_on` is read by `assert_dependencies_met`; a dependency is met only when its project is `closed` or `archived`; a key naming no project fails closed. | `crates/actions/src/programme.rs:31,49`; called at `crates/actions/src/process/runs.rs:301` and `crates/actions/src/board/projects.rs:676` |
| Approvals | **Partial.** `approvals.request` records `requested_by`; `approvals.decide` writes the decision under `required_decisions` and the `(approval_id, approver_id)` index stops one approver deciding twice. | `crates/actions/src/control/approvals.rs:280-342` (request), `:50-100` (decide), `:342` (`requested_by`) |
| Refused self-approval | **Absent.** `approvals.decide` uses `ctx.actor_id` as the approver and never compares it with the pending row's `requested_by`. A requester can decide their own gate. | `crates/actions/src/control/approvals.rs:83`; no `requested_by` comparison in the decide path |
| Baseline, change request, registers | **Absent.** No `project_baseline` or `project_register_item` anywhere in `crates/`, `migrations/` or tests. | `git grep -n 'project_baseline\|project_register_item' -- crates migrations` → 0 |
| WSJF | **Absent.** No WSJF code; the only occurrence is the programme gate text. The four typed inputs have no home. | `git grep -n 'WSJF' -- crates migrations` → 0 |
| Portfolio in-flight set | **Absent.** `programmes.list/get` and `project_stakeholder` exist; there is no computed portfolio read model and no in-flight rule. | `crates/actions/src/portfolio/programmes.rs:60,107,200`; `migrations/0008_s08_portfolio.sql:36` (`project_stakeholder`) |
| Dependency edges and cycle refusal | **Absent.** `project_dependency` does not exist; dependency order lives in `meta.depends_on`, which cannot express edge kinds and cannot detect a cycle at creation. | `git grep -n 'project_dependency' -- crates migrations` → 0 |
| MSP rows | **Absent.** No `programme_tranche`, `benefit_profile`, `benefit_link`, `benefit_transition`, `stakeholder_profile` or `programme_baseline`. | `docs/evidence/v2-coverage.md` rows all `new`; grep → 0 |
| T0 organisation spine | **Built and closed.** Jobs, releases, bindings and the organisation tables are in `migrations/0040_organisation.sql`; T0 is `closed` in the live programme. | live `projects.get` T0; `migrations/0040_organisation.sql` |

The practical consequence: today a project can be created and a card can run, but the programme
cannot answer "what did we promise, what changed, why is this work before that work, and which
benefit does it serve?" The gate proves order only through a JSON list written by the seed; the
approval record proves a decision only if the requester is not the decider, which is not checked.

## Reuse sources

Every T1 table and action is a new row in the existing engine, not a new subsystem. The reusable
pieces, and the question each answers for the design:

| Source | What is reusable | Question for the architecture |
|---|---|---|
| `migrations/0002_domain.sql:18,33,196,231` | `programme`, `project`, `approval`, `approval_decision` — the aggregates and the one gate primitive | Does the baseline hang off `project` or off a new `project_baseline` row? What does a change request reference? |
| `crates/actions/src/control/approvals.rs` | request/decide/list, `required_decisions`, `approval_decision`, the dual-control unique index | Where is the requester/executor exclusion enforced, and does it apply to V1 gates too? |
| `crates/actions/src/programme.rs` | `assert_dependencies_met`, the `409 blocked_by` branch, the fail-closed rule | Do the new edges replace `meta.depends_on` or run beside it during the transition? |
| `crates/actions/src/board/projects.rs:476` | the `projects.update` meta merge and its seed-key preservation | Does a project edit write plan facts through `projects.update` or a new `projects.plan` action? |
| `migrations/0007_requirements.sql:43,61` | V1's `outline`/`outline_node` tree and its ordering | Is `wbs_node` a replacement, a sibling, or a view? The open question defaults to a new table with no backfill. |
| `migrations/0008_s08_portfolio.sql:36` | `project_stakeholder` (who is involved) | How does the MSP `stakeholder_profile` (concerns, influence, support, engagement) relate without duplicating it? |
| `crates/actions/tests/` and `crates/api/tests/approval_dual.rs` | the real-Postgres test harness, fixture builders, the dual-control test shape | Which of the ten T1 scenarios are pure action tests and which need the API layer? |
| `crates/store/src/` | the tenant-scoped transaction helpers, paging, version/If-Match | Do the new reads use `begin_scoped_read_only` and the existing page type? |
| `seed/programme.json` + `meta.depends_on` | the programme's declared order and the 48-project seed | How does the new edge table get populated without inventing a second programme list? |

The wider estate was checked for a plan-spine implementation: SPEC_V2 §11.2 names no
project/portfolio/baseline service among the tools the conveyor binds, and the legacy fr/RM and
Planka surfaces are replaced at cutover (S14), not imported (SPEC_V2 §11.2 and §14). There is nothing to import;
the reuse is the engine, not a dependency.

## Build vs reuse

**Build the spine in the conveyor.** The plan-spine rows are tenant-scoped facts that every later
slice reads; a separate service would create a second source of truth for the same projects and
would have to reimplement the approval and tenancy primitives. The build is five new tables/migrations
and two action families, exercised through the existing action layer.

The alternatives considered and rejected:

1. **Port a WBS from the V1 `outline` tree.** Rejected as the primary model. `outline_node` is a
   requirements outline with no typed WSJF inputs, no baseline, and no acceptance-by-artefact. A
   new `wbs_node` with a project-scoped tree and the four typed integers is smaller than a
   migration of V1 rows, and it leaves `outline` untouched (open question 1's default).
2. **Keep `meta.depends_on` as the only dependency model.** Rejected. It is a JSON list on one
   project, cannot name an edge kind or a status, and cannot refuse a cycle at creation. The new
   `project_dependency` edge table becomes the source; the gate can read it after the transition,
   with the JSON list retained as the seed's declared order until the seed is migrated.
3. **Store the WSJF score.** Rejected. The spec is explicit: the four inputs are stored, the score
   is computed on read. Storing it would make a stale score look like a fact.
4. **Build the T10 cadence and benefits-realization procedures here.** Rejected. T1 owns the rows
   and the gates; the cadence materialisation, PI planning and the realization procedure are T10.
   The benefit profile's six field groups are T1 because the row is the measurement record.

## Risks

| Risk | Why it matters | Control |
|---|---|---|
| Two dependency sources | `meta.depends_on` and `project_dependency` can disagree, and the gate could read the wrong one | Design one adapter: the gate reads the edge table when present, falls back to `meta.depends_on` only for unmigrated seed rows; a test asserts the fallback ordering |
| Baseline semantics | A "baseline" that is a copy of current rows is a forecast, not a freeze | The baseline stores an immutable snapshot and a taken-at/approved-by; later row changes never update it; a test changes the rows after the take and reads the frozen snapshot |
| Change-request bypass | A row edit that skips the register makes the baseline meaningless | The change is a `project_register_item(kind='change')` with a required impact block; a direct edit is not the change path; the architecture names which actions write the register |
| Self-approval | A requester deciding their own gate defeats every later gate | Enforce in the domain/action, not the UI; extend `approval_dual.rs`; the negative test is the acceptance |
| Overlap with V1 outline | Two trees with similar names confuse the model and the console | `wbs_node` is a new, project-scoped table; `outline` is untouched and out of the T1 page; the open question is recorded, not silently resolved |
| MSP scope creep | Building T10's cadence or realization procedure inside T1 expands the unit past one PR | T1 builds the rows and the refusal rules; T10 builds the cadence and realization procedures; the boundary is in the issue's Out of scope |
| Benefit profiles without baselines | A profile with invented numbers would poison the programme's benefit track | The six-group profile is a mandatory record; the refusal test is P5.1; a missing baseline is a gap, never a default |
| The engine is not required | T1's tests are local Postgres; no A5 run is needed | The unit proves every scenario with real Postgres integration tests, as the issue's Deployment prerequisite says |

## What this analysis changes for the build

The build order follows the dependencies inside the spine: the baseline and register first (P1),
then the WSJF inputs on the WBS row (P2), then the portfolio read (P3), then the edge table and its
cycle refusal (P4), then the MSP rows and their refusals (P5). The approval requester exclusion is
the one cross-cutting change: it must land in the approval action before P1's change-request gate
is meaningful. The T1 build remains blocked by #46 (ADR 0005's absorption sequence) and by P0; this
analysis and the architecture beside it are the project's inception artefacts, not a claim on its
build units.
