---
document_id: "01a27596-74c0-7513-9557-26ec85cbb702"
version: 1
title: "Statement Of Architecture Work — Eval builder"
project: "S19"
unit: "artefact:S19:statement-of-architecture-work:6798f1469f02e20f"
category: "statement-of-architecture-work"
published_at: "2026-12-14T17:40:23.982432+00:00"
---

# Statement Of Architecture Work — Eval builder

## Assignment

What the architecture work is asked to deliver and for whom.

```json
{
  "category": "statement-of-architecture-work",
  "count": 1,
  "rows": [
    {
      "approval_id": "01a2293f-3bdd-7a56-907f-1945ad07614f",
      "approved_at": "2026-11-29T21:39:01.294809+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_criteria": "The gate is the plan's \u00a77 twelve-step sequence: ten tables row-level-security forced and migration 0026 present in `_sqlx_migrations`; a second pending sign-off refused by `uq_appr_eval_pending`; no run without both sign-offs, with the refusal naming the missing gate and an edit voiding a decided sign-off whose artifact digest no longer matches; the subject input type carrying no `expected` bytes; the held-out wall enforced by access rather than by a prompt; a failed attempt unable to occupy its `(case, rep)` slot; cost derived with a negative column count asserting no eval table has a cost column; the oracle \u2248100% and null \u22480% controls plus the judge's three known negatives; the variant grammar, the grade-object shape and the label length enforced as database invariants; no answer-key or sign-off action machine-reachable; the served surface matching `served-spec.lock.json`; and the whole suite under fmt and clippy. `acceptance/programme/S19.toml` is the manifest that carries this gate.",
        "assignment": "The architecture work assigns S19 the eval instrument as a product surface: ten eval tables, a frozen `eval_version` under one digest, cases with a write-only `expected`, metrics with a declared grader kind, two literal sign-off pauses, a per-case driver that invokes through the action engine, four graders, a recomputable report and a construction audit. The work replaces the skill's file layout \u2014 `results.jsonl`, `traces/` and `report.html` under `.claude/hillclimb/<flow>/` \u2014 with rows: the rows are the record, the files are the export. The statement is retrospective, describing the assignment the plan set and the state the 2026-11-28 snapshot carries.",
        "contract": "The contract commits to one invocation path \u2014 the runner calls a registered action through S04's engine and never builds a model request of its own \u2014 and to one model call, S10's `completions.create` against `inference-router`. Sign-offs are S06 `approval` rows with a nullable `eval_id` and their own partial unique index, an additive ALTER on S03's table recorded as a contract change, so a sign-off is answerable in the web, Telegram and MCP channels with no second escalation primitive. Cost is derived from `inference_call`, never stored (D23): `inference_call.caller_kind` gains `eval` and the table gains a nullable `eval_run_id` that references S19's run and never a `benchmark_run` id. The answer key is structurally unreachable \u2014 no view, export or agent tool carries `expected`, and `evals:approve` is absent from `AGENT_TOOLS` along with `eval_signoffs.*` and `eval_runs.start`.",
        "responsibilities": "The programme architect authors this retrospective set under the standing delegation; the Architecture Board reviews the Phase A\u2013D artefacts and the SoAW; the SRO is accountable for the capability and the tranche outcome; the eval author, a tenant member holding `evals:write`, builds and edits the instrument; an owner or admin holding `evals:approve` signs the inputs, the grading, the cost and the harness, and starts a full run; S12 owns the six screens the plan declares. The author of the pack is not the accepting role, so the separation of duties holds.",
        "retrospective": "This statement is authored on 2026-11-28 for the tranche-8 rework. No contemporaneous statement of architecture work exists: the delivery was recorded in the slice plan and its issues, and the project row stays active. The statement therefore records the terms the plan set, the decisions \u00a79 closes and the open questions \u00a710 leaves, and it names what the snapshot does and does not prove rather than implying a ceremonial review that never happened.",
        "scope": "In scope are the ten tables, the `approval.eval_id` column and its partial unique index, the thirty-three actions, the `evals:read`, `evals:write` and `evals:approve` scopes, the seven events, the four jobs (`eval.case.run`, `eval.run.tick`, `eval.reap`, `eval.prune`), the three built-in versioned prompts, and screens 15\u201320 declared so S12 cannot invent them. Out of scope are any UI built here, any model call of S19's own \u2014 the runner invokes a registered action and never reconstructs a request \u2014 model or embedding hosting, the hillclimb loop and cost search (S20), the benchmark instrument (S17/S18), absorbing `inference-router` or `billing_service`, and grading paths rather than outcomes for agentic subjects."
      },
      "created_at": "2026-11-29T21:38:57.873921+00:00",
      "id": "01a2293f-34dd-775d-9da4-522966296836",
      "kind": "statement_of_architecture_work",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Statement of Architecture Work \u2014 S19 Eval Builder (retrospective, 2026-11-28)",
      "updated_at": "2026-11-29T21:39:01.294809+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

```json
{
  "category": "statement-of-architecture-work",
  "count": 43,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-11-19T07:50:28.603416+00:00",
      "approved_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "body": {
        "acceptance_criteria": [
          "D1 \u2014 the artefact standard and repository: a catalog's entries are rows, an approved artefact is immutable and a supersede writes version 2, and a reuse link is searchable across plateaus.",
          "D2 \u2014 the Preliminary capability: the tailored profile names each phase's mandatory set by plateau, the board is a governance body row, and a maturity assessment carries all nine dimensions and a skills assessment all seven categories.",
          "D3 \u2014 the architecture project and phase gates: an approved artefact set and a live contract advance a phase, a draft artefact refuses the advance naming the artefact, and a contract change re-opens the gate.",
          "D4 \u2014 delivery compliance: a design gate without a live contract refuses, a superseded contract refuses naming its status, and one compliance level per review and a dated waiver without an owner are refused.",
          "D5 \u2014 change management: a review's exactly-one outcome is a change row or a kata candidate, and a review with no verdict cannot close the phase.",
          "D6 \u2014 the console surface: the Architecture destination renders its tabs from the live aggregates and each interaction records state."
        ],
        "assignment": "Deliver the TOGAF ADM capability as rows and actions in the one workspace: the artefact standard and repository, the Preliminary capability, the architecture project and its phase gates, delivery compliance, change management, and its console surface.",
        "responsibilities": "The programme architect (the maintainer sessions under the owner's authority) delivers and evidences each deliverable; the Architecture Board reviews and approves; the programme owner accepts the capability.",
        "scope": "The eleven tables of migration 0054 and the 26 architecture.* actions that expose them; the four ADM contract kinds; the seeded ten-type artefact standard; the Architecture Board; the maturity and skills baselines; and the Architecture capability screen (D6). The design is docs/plans/T9-architecture-capability.md."
      },
      "created_at": "2026-11-19T07:42:46.140382+00:00",
      "id": "01a1f2c2-0e1a-787f-9011-46b424d1ec71",
      "kind": "statement_of_architecture_work",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d35-7bd1-945d-cea12c5dfd6d",
      "requested_by": null,
      "status": "superseded",
      "superseded_by_id": "01a2023e-4e59-75ad-b2ab-fd7d014511d2",
      "supersedes_id": null,
      "title": "Statement of Architecture Work \u2014 the TOGAF ADM capability (T9)",
      "updated_at": "2026-11-22T07:52:45.884024+00:00",
      "version": 3
    },
    {
      "approval_id": "01a1fdd2-74eb-7fe3-a424-cdf02d021931",
      "approved_at": "2026-11-21T11:16:38.828544+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_criteria": "acceptance/programme/P0.toml is green against the live record at the published SHA",
        "assignment": "Rework the programme definition project P0 by the reconstituted MSP/TOGAF lifecycle (U5a, issue #526).",
        "delegation_ref": "01a1fb9f-ac2d-732d-b274-1079be3dd2b3",
        "manifest": "acceptance/programme/P0.toml",
        "responsibilities": {
          "approver": "conveyor-approver",
          "architecture board": "conveyor-architecture-board",
          "programme architect": "conveyor-e2e"
        },
        "retrospective": true,
        "scope": "the 21 programme-definition outputs, the charter and scope baseline, the benefit and governance baselines, the tranche-0 record and the closure review"
      },
      "created_at": "2026-11-21T11:16:21.046667+00:00",
      "id": "01a1fdd2-5041-7f80-8032-3305751d498c",
      "kind": "statement_of_architecture_work",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Statement of Architecture Work \u2014 P0 programme definition (retrospective, U5a)",
      "updated_at": "2026-11-21T11:16:38.828544+00:00",
      "version": 2
    },
    {
      "approval_id": "01a1ff2f-c76b-7bfe-b71a-a39294a95644",
      "approved_at": "2026-11-21T17:38:09.721121+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_criteria": "acceptance/programme/S01.toml is green against the live record at the published SHA; the decision record marks the unmeasured values not recoverable.",
        "assignment": "Rework the UI-stack spike by the reconstituted lifecycle (U5a, #526); the decision itself was made 2026-11-08.",
        "manifest": "acceptance/programme/S01.toml",
        "responsibilities": {
          "approver": "conveyor-approver",
          "architecture board": "conveyor-architecture-board",
          "programme architect": "conveyor-e2e"
        },
        "retrospective": true,
        "scope": "ADR 0001 and its measured table: interaction TTI, bundle, first render, drag frames, SSE\u2192DOM, memory, cold build and auth."
      },
      "created_at": "2026-11-21T17:36:38.122067+00:00",
      "id": "01a1ff2e-7974-74cd-be6d-377e3c0071a4",
      "kind": "statement_of_architecture_work",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d27-724c-9bae-af96b2d926b1",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Statement of Architecture Work \u2014 S01 (retrospective, 2026-11-21)",
      "updated_at": "2026-11-21T17:38:09.721121+00:00",
      "version": 2
    },
    {
      "approval_id": "01a1ff37-f693-7336-8c6d-fe98f6f5c7b7",
      "approved_at": "2026-11-21T17:47:05.975622+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_criteria": "acceptance/programme/S00.toml is green against the live record at the published SHA; the inventory's 244 dropped rows are the gate's evidence.",
        "assignment": "Rework the usage inventory project by the reconstituted lifecycle (U5a, #526); the inventory itself was delivered 2026-11-07/08.",
        "manifest": "acceptance/programme/S00.toml",
        "responsibilities": {
          "approver": "conveyor-approver",
          "architecture board": "conveyor-architecture-board",
          "programme architect": "conveyor-e2e"
        },
        "retrospective": true,
        "scope": "The 1,300-row parity inventory: 218 used, 295 rare, 543 unused, 244 dropped, across fr (798), RM (314), Planka (96) and n8n (92)."
      },
      "created_at": "2026-11-21T17:46:54.771712+00:00",
      "id": "01a1ff37-e240-779b-aab5-74a3fa86ecad",
      "kind": "statement_of_architecture_work",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Statement of Architecture Work \u2014 S00 (retrospective, 2026-11-21)",
      "updated_at": "2026-11-21T17:47:05.975622+00:00",
      "version": 2
    },
    {
      "approval_id": "01a1ff3c-8f0f-7326-b8a7-2de4d2eb6597",
      "approved_at": "2026-11-21T17:52:06.626934+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_criteria": "Four, each with its check: (1) the public site renders the programme from Postgres \u2014 `data/snapshot.js` carries the programme's rows and the public sidebar names it only when the snapshot does (#470, 7d4e0d27); (2) a published output appears at its stable URL \u2014 165 committed output pages, every one named by `docs/design/docs/outputs.js` (#516, 06ba0fe3); (3) signed out there is no API request and no write control \u2014 `node docs/design/scripts/check-console.cjs`; (4) the pack's claims are checked like code \u2014 `build-coverage.py --check`, `build-docs.py --check` and the surface checks in the `design-pack` job of `.github/workflows/ci-public.yml`. The project's own gate is `acceptance/programme/DESIGN-PUBLISH.toml`.",
        "assignment": "Deliver to the programme owner, the Architecture Board and every outside reader the published studio design pack that makes the SPEC_V2 operating model readable and challengeable from a browser, and keep it live from the application image. This is the Phase A architecture work of a programme-level project in tranche 0, held to `docs/design/STUDIO-SPEC.md`. Recorded retrospectively on 2026-11-21: the pack was built and published by units #32, #33, #36, #37, #89, #97, #103 and #149, all closed.",
        "manifest": "acceptance/programme/DESIGN-PUBLISH.toml",
        "responsibilities": {
          "approver": "conveyor-approver",
          "architecture board": "conveyor-architecture-board",
          "programme architect": "conveyor-e2e"
        },
        "retrospective": true,
        "scope": "The Phase A artefact set at plateau psa \u2014 stakeholder map (matrix), driver/goal/objective catalog, requirements catalog and solution concept (diagram) \u2014 with the Phase B\u2013D catalogues: business capability map, data entity catalog and technology standards. The published surfaces: `studio.html` offline, `https://conveyor.nonagentic.ai/design/` from the app image, `/design/data/snapshot.js` read from the tenant's rows, and `/design/docs/output-<id>.html` for every published output. Out of scope: any V2 backend aggregate, any signed-out write path, and the retired homepage mirror."
      },
      "created_at": "2026-11-21T17:51:55.933191+00:00",
      "id": "01a1ff3c-7aad-7dda-820e-1c7d85fe70a8",
      "kind": "statement_of_architecture_work",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d39-7414-b43c-450de170ffe1",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Statement of Architecture Work \u2014 DESIGN-PUBLISH: the published studio design pack",
      "updated_at": "2026-11-21T17:52:06.626934+00:00",
      "version": 2
    },
    {
      "approval_id": "01a1ff41-2c98-7646-b835-7c7a96e1ca6e",
      "approved_at": "2026-11-21T17:57:08.762631+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_criteria": "The manifest `acceptance/programme/SPEC-V2.toml` is green: the closure review exists, every declared closure output (`evidence`, `closure-review`) is published, and the project re-closes through the one gate decided by an approver other than its requester. The Phase-G compliance review records exactly one standard level against this contract and cites the published standing delegation. The seven A\u2013D artefacts are approved rows with their entries; no outcome-level claim substitutes for them.",
        "assignment": "Produce and publish SPEC V2 as the programme's adopted operating model, and prove it through the programme's executable acceptance. The work is the document and its decision set \u2014 `docs/SPEC_V2.md`, decisions D28\u2013D63 \u2014 with the ownership, organisational, work, decision, tool and rigour models it defines. This Statement of Architecture Work is recorded retrospectively on 2026-11-21 for the tranche-0 rework (issue #526) under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; the project's real, contemporaneous statement was never recorded and is not recoverable.",
        "manifest": "acceptance/programme/SPEC-V2.toml",
        "responsibilities": {
          "approver": "conveyor-approver",
          "architecture board": "conveyor-architecture-board",
          "programme architect": "conveyor-e2e"
        },
        "retrospective": true,
        "scope": "The V2 document and its decisions, and the phase A\u2013D architecture artefacts this contract governs: the stakeholder map, the driver/goal/objective catalog, the requirements catalog and the solution concept (phase A); the business capability map (phase B); the data entity/data component catalog (phase C); the technology standards catalog (phase D). Not in scope: V1's S-slices (not re-opened), the V2 delivery slices T0\u2013T17 (their own projects), and `docs/SPEC_LEGACY_KAG.md` (D54)."
      },
      "created_at": "2026-11-21T17:56:58.859998+00:00",
      "id": "01a1ff41-19f9-77bb-aa4a-f416f0d758e3",
      "kind": "statement_of_architecture_work",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d39-7f3b-bd04-211f7dfe1e50",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Statement of Architecture Work \u2014 SPEC-V2, the organisational operating model (retrospective, 2026-11-21)",
      "updated_at": "2026-11-21T17:57:08.762631+00:00",
      "version": 2
    },
    {
      "approval_id": "01a1ff45-c6f7-7a7d-ab9f-0c9c8293147e",
      "approved_at": "2026-11-21T18:02:10.160888+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_criteria": "acceptance/programme/T0.toml is green against the live record at the published SHA: a job is created, a release is published, a binding pins its hash, a run on a retired binding refuses 409 job_binding_stale, no concept has two stores, and a test-only third executor kind registers without editing the run path. The A\u2013D set is approved, the delivery contract is live and board-approved, the Phase-G review cites the published standing delegation, and the closure gate is decided by an approver other than its requester.",
        "assignment": "Rework the V2 slice T0 (SPEC_V2 \u00a712, issue #34) by the reconstituted TOGAF/MSP lifecycle: produce and publish the Phase A\u2013D mandatory artefacts, the charter and the delivery contract, the Phase-G compliance review and the closure review, declare the closure outputs and re-close through the one gate.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/T0.toml",
        "responsibilities": {
          "approver": "conveyor-approver",
          "architecture board": "conveyor-architecture-board",
          "programme architect": "conveyor-e2e"
        },
        "retrospective": true,
        "scope": "the model and its invariants (SPEC_V2 \u00a73 P1\u2013P11, \u00a74.1\u2013\u00a74.6, \u00a710.1, \u00a710.3): the organisation spine \u2014 industry, ordered departments, job_catalogue, the immutable job_release and the tenant-scoped job_binding; the decision-ladder types; and the internal Executor contract. The action contracts are those the registry serves and served-spec.lock.json pins. Execution behaviour is T2; the plan spine is T1; the tool platform is T13."
      },
      "created_at": "2026-11-21T18:02:00.126911+00:00",
      "id": "01a1ff45-b2ce-7276-8a88-cf3d744e7976",
      "kind": "statement_of_architecture_work",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d32-7734-98da-fb7f1e2386c7",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Statement of Architecture Work \u2014 T0 Model and contracts (retrospective, U5a)",
      "updated_at": "2026-11-21T18:02:10.160888+00:00",
      "version": 2
    },
    {
      "approval_id": "01a1ff84-57c3-7f67-9229-94bf0188732d",
      "approved_at": "2026-11-21T19:10:30.370289+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_criteria": "acceptance/programme/S02.toml is green against the published snapshot at the recorded SHA, with the S2 gate proven: two tenants isolated including RLS, and login works. The long-job lease/recovery proof under two workers was issue #2's P2; it is proved by `apps/server/tests/jobs_lease_two_workers.rs` at d367a4a9, and issue #2 closes with the lane PR.",
        "assignment": "Rework the delivered S02 skeleton by the reconstituted MSP/TOGAF lifecycle (U5a, issue #526, tranche 1), recording the A\u2013D artefacts, the delivery contract and the Phase-G compliance review, and closing the project once the long-job proof issue #2 named is landed in this batch.",
        "responsibilities": {
          "approver": "conveyor-approver",
          "architecture board": "conveyor-architecture-board",
          "programme architect": "conveyor-e2e"
        },
        "retrospective": true,
        "scope": "The ten-member workspace and one `conveyor` binary delivered by S02: eleven platform tables in `migrations/0001_platform.sql`, forced RLS on the nine tenant-owned tables, OIDC and development authentication, the fail-closed `app_licence` gate, the fenced job runner, the replaying `/api/events` stream, and the declared `shell/login` surface for S12."
      },
      "created_at": "2026-11-21T19:10:20.569282+00:00",
      "id": "01a1ff84-4425-75d9-8772-08e09cf71069",
      "kind": "statement_of_architecture_work",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d27-7b45-abb5-bf851a4c3d4a",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Statement of Architecture Work \u2014 S02 Skeleton (retrospective, 2026-11-21)",
      "updated_at": "2026-11-21T19:10:30.370289+00:00",
      "version": 2
    },
    {
      "approval_id": "01a1ff89-1794-79d0-8707-f7614987ee7c",
      "approved_at": "2026-11-21T19:15:42.114015+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_criteria": "The SPEC_V2 \u00a712 T1 gate: one project with a baseline, a change request and a refused self-approval; WSJF recomputes from inputs; the portfolio view lists the in-flight set; a dependency cycle is refused; a benefit profile without baseline, target, method or owner is refused; a benefit-map edge names its five levels. The ten issue-#72 scenarios are proved by the named real-Postgres tests in crates/actions/tests/plan_spine.rs and crates/api/tests/approval_dual.rs; the rework's acceptance instrument is acceptance/programme/T1.toml. The A\u2013D set is approved, the delivery contract is live and board-approved, the Phase-G review cites the standing delegation, and the closure gate is decided by an approver other than its requester.",
        "assignment": "Rework the V2 slice T1 (SPEC_V2 \u00a712, issue #72) by the reconstituted TOGAF/MSP lifecycle: produce and publish the seven mandatory Phase A\u2013D artefacts, the charter and the delivery contract, take the project baseline with the one WBS deliverable, record the Phase-G compliance review, publish the project's expected outputs (`project-brief`, `evidence`) and the closure review, and re-close through the one gate.",
        "responsibilities": {
          "approver": "conveyor-approver",
          "architecture board": "conveyor-architecture-board",
          "programme architect": "conveyor-e2e"
        },
        "retrospective": true,
        "scope": "the plan spine and programme-definition rows of SPEC_V2 \u00a712: wbs_node, project_baseline, project_register_item, project_dependency, programme_cadence, programme_tranche, benefit_profile, benefit_link, benefit_transition, stakeholder_profile, programme_baseline, and the widened governed_asset kinds; the spine action families; and the requester/executor exclusion in approvals.decide. Out of scope: the decision ladder (T2), the PM job (T3), cadence materialisation and PI planning and the benefits-realization procedure (T10), metrics (T11), and any migration of V1's outline tree."
      },
      "created_at": "2026-11-21T19:15:31.506201+00:00",
      "id": "01a1ff89-02bd-7b6d-902e-ffa5902cc7f5",
      "kind": "statement_of_architecture_work",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d32-7c81-8365-371217d16ef7",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Statement of Architecture Work \u2014 T1 Plan spine (retrospective, U5a)",
      "updated_at": "2026-11-21T19:15:42.114015+00:00",
      "version": 2
    },
    {
      "approval_id": "01a1ff8d-b4cd-74f9-9f32-2b9f6cae33cd",
      "approved_at": "2026-11-21T19:20:43.741951+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_criteria": "acceptance/programme/T11.toml is green against the published snapshot at the re-close: every metric and every metering level recomputes from rows; the reconciliation with billing_service is exact at six decimals or opens an incident; a C0\u2013C5 level moves only when the measured evidence crosses its recorded threshold, naming that threshold version; a gate that never refused is flagged. The A\u2013D set is approved, the delivery contract is live and board-approved, the Phase-G review cites the published standing delegation, and the closure gate is decided by an approver other than its requester.",
        "assignment": "Rework the V2 slice T11 (SPEC_V2 \u00a77.5, \u00a710.4, \u00a712; issues #84 and #458) by the reconstituted TOGAF/MSP lifecycle: produce and approve the Phase A\u2013D mandatory artefacts, this Statement of Architecture Work, the delivery contract, the Phase-G compliance review and the closure review; publish the declared outputs; and re-close the project through the one gate.",
        "responsibilities": {
          "approver": "conveyor-approver",
          "architecture board": "conveyor-architecture-board",
          "programme architect": "conveyor-e2e"
        },
        "retrospective": true,
        "scope": "The metrics, metering and maturity capability delivered by #84 (commit 183f5111, 2026-11-19) and the live Metering screen delivered by #458 (commit 0a8a6e95, 2026-11-20): migration 0059_metrics.sql, crates/domain/src/metrics.rs, crates/store/src/metrics.rs, crates/actions/src/metrics/mod.rs, the eight metrics actions, the billing.summary reconciliation input, the incident card type, the served-spec lock and the console screen. Charging, eval/benchmark-ledger quality metrics, knowledge metrics without ledgers and per-tool health are out of scope."
      },
      "created_at": "2026-11-21T19:20:34.079029+00:00",
      "id": "01a1ff8d-a0ad-7a91-b026-d9a2575daa3f",
      "kind": "statement_of_architecture_work",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d36-782b-8b18-ff07a64dedbe",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Statement of Architecture Work \u2014 T11 Metrics, metering and maturity (retrospective, 2026-11-21)",
      "updated_at": "2026-11-21T19:20:43.741951+00:00",
      "version": 2
    },
    {
      "approval_id": "01a2005a-8c6e-708a-84df-ab16d175072e",
      "approved_at": "2026-11-21T23:04:28.797665+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_criteria": "The SPEC_V2 \u00a712 T2 gate: one audit shape across a rule, a laya and a human decision; a tenant refinement changes a threshold without a code change; every decision pins the refinement and laya-config versions it read; and a generated draft cannot transition a card. The first three are proved by named tests in `crates/actions/tests/decision_ladder.rs`; the fourth is proved on the `ladder.apply_draft` and `documents.update` paths only, and is refuted on the `documents.compose` create path by v1-t2-1. The rework's acceptance instrument is `acceptance/programme/T2.toml`. The A\u2013D set and this contract are board-approved, and the Phase-G review cites the standing delegation and records the compliance level non_conformant.",
        "assignment": "Rework the V2 slice T2 (SPEC_V2 \u00a77 and \u00a712, issue #73) by the reconstituted TOGAF/MSP lifecycle: produce and publish the seven mandatory Phase A\u2013D artefacts, the charter, this Statement of Architecture Work and the delivery contract, record the project's one WBS deliverable, take the Phase-G compliance review against the \u00a712 gate, and publish the project's expected outputs (`project-brief`, `evidence`). The project remains ACTIVE in this pass: v1-t2-1 (a generated draft can be attached by `documents.compose` with no gate) blocks the fourth gate clause, so no closure is attempted.",
        "responsibilities": {
          "approver": "conveyor-approver",
          "architecture board": "conveyor-architecture-board",
          "programme architect": "conveyor-e2e"
        },
        "retrospective": true,
        "scope": "the decision ladder and generation split of SPEC_V2 \u00a77: the `decision` write shape and its three rungs; `decision_option`, `decision_policy`, `decision_policy_refinement` and `laya_inference_config`; the `ladder.*`, `decision_policies.*`, `refinements.*` and `laya_configs.*` actions; the human gate and the `draft.apply` gate; and the real-Postgres acceptance suites `decision_ladder.rs` and `ladder_human_gate.rs`. Out of scope: the PM job (T3), the tool platform (T13), metrics and metering (T11), T10 cadence work, the S15 judge's laya call, and the ADR board's `decisions.*` family."
      },
      "created_at": "2026-11-21T23:04:18.681795+00:00",
      "id": "01a2005a-7886-7f2d-9b49-53d174544ee9",
      "kind": "statement_of_architecture_work",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d33-7282-b7b0-6dde32c38ab1",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Statement of Architecture Work \u2014 T2 Decision ladder (retrospective, U5a)",
      "updated_at": "2026-11-21T23:04:28.797665+00:00",
      "version": 2
    },
    {
      "approval_id": "01a20061-d19f-7269-9f5c-113f3aeb0001",
      "approved_at": "2026-11-21T23:12:26.539242+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_criteria": "The SPEC \u00a78 S3 gate: proptest on transitions and schema review. Property (a) \u2014 no transition leaves list.kind and archived_at contradictory, proved by board.rs::archived_implies_the_card_sits_in_an_archive_list and ::restore_off_a_non_archive_list_is_an_error. Property (b) \u2014 claim not granted twice without release or expiry, proved as tested by claim_race.rs::thirty_two_racers_get_exactly_one_grant_and_the_fence_is_monotonic, with the lease-exclusivity half recorded as the P1 package v1-s03-1. Property (c) \u2014 one pending approval per (run, gate), proved by approval_race.rs::sixteen_racers_create_exactly_one_pending_approval. Property (d) \u2014 terminal run and dense revision, proved by transitions.rs::a_terminal_run_rejects_every_transition_and_a_revision_is_dense. Tenant isolation is proved by rls_domain.rs::the_fourteen_domain_tables_isolate_runtime_owner_and_superuser. The schema review against data-arch \u00a72.3/\u00a72.4 admits the P2 package v1-s03-2. The rework's acceptance instrument is acceptance/programme/S03.toml; the closure gate is decided by an approver other than its requester.",
        "assignment": "Rework the V1 slice S03 (SPEC \u00a76, \u00a78 S3) by the reconstituted TOGAF/MSP lifecycle: produce and publish the seven mandatory Phase A\u2013D artefacts, the charter and the delivery contract, take the project baseline with the one WBS deliverable, record the Phase-G compliance review, publish the project's expected outputs (`project-brief`, `evidence`) and the closure review, and re-close through the one gate on the P0-only gate.",
        "responsibilities": {
          "approver": "conveyor-approver",
          "architecture board": "conveyor-architecture-board",
          "programme architect": "conveyor-e2e"
        },
        "retrospective": true,
        "scope": "the baseline domain of SPEC \u00a75.3 and \u00a76: the fourteen tables of migrations/0002_domain.sql (programme, project, board, list, card_type, card, run, approval, approval_decision, governed_asset, trace_link, catalogue_entry, revision, andon_state), the may_move matrix and the run/approval/asset state machines, the store `_tx` modules with TenantId, and the catalogue_entry.kind vocabulary. Out of scope: every route and action (S04\u2013S06), the board satellites (S05), channels and delivery (S06), outlines, quality and project_request (S07), models, views and portfolio registers (S08), documents and secrets (S09), conversations (S10), procedures (S11), workflow (S13) and the capability columns (S15)."
      },
      "created_at": "2026-11-21T23:12:15.079018+00:00",
      "id": "01a20061-bd73-7a89-b08c-bd8b867eb061",
      "kind": "statement_of_architecture_work",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d28-743b-86c7-0d0698ed69c1",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Statement of Architecture Work \u2014 S03 Domain and schema (retrospective, 2026-11-21)",
      "updated_at": "2026-11-21T23:12:26.539242+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Scope

The boundaries, the artefacts expected and the phase set.

```json
{
  "category": "statement-of-architecture-work",
  "count": 1,
  "rows": [
    {
      "approval_id": "01a2293f-3bdd-7a56-907f-1945ad07614f",
      "approved_at": "2026-11-29T21:39:01.294809+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_criteria": "The gate is the plan's \u00a77 twelve-step sequence: ten tables row-level-security forced and migration 0026 present in `_sqlx_migrations`; a second pending sign-off refused by `uq_appr_eval_pending`; no run without both sign-offs, with the refusal naming the missing gate and an edit voiding a decided sign-off whose artifact digest no longer matches; the subject input type carrying no `expected` bytes; the held-out wall enforced by access rather than by a prompt; a failed attempt unable to occupy its `(case, rep)` slot; cost derived with a negative column count asserting no eval table has a cost column; the oracle \u2248100% and null \u22480% controls plus the judge's three known negatives; the variant grammar, the grade-object shape and the label length enforced as database invariants; no answer-key or sign-off action machine-reachable; the served surface matching `served-spec.lock.json`; and the whole suite under fmt and clippy. `acceptance/programme/S19.toml` is the manifest that carries this gate.",
        "assignment": "The architecture work assigns S19 the eval instrument as a product surface: ten eval tables, a frozen `eval_version` under one digest, cases with a write-only `expected`, metrics with a declared grader kind, two literal sign-off pauses, a per-case driver that invokes through the action engine, four graders, a recomputable report and a construction audit. The work replaces the skill's file layout \u2014 `results.jsonl`, `traces/` and `report.html` under `.claude/hillclimb/<flow>/` \u2014 with rows: the rows are the record, the files are the export. The statement is retrospective, describing the assignment the plan set and the state the 2026-11-28 snapshot carries.",
        "contract": "The contract commits to one invocation path \u2014 the runner calls a registered action through S04's engine and never builds a model request of its own \u2014 and to one model call, S10's `completions.create` against `inference-router`. Sign-offs are S06 `approval` rows with a nullable `eval_id` and their own partial unique index, an additive ALTER on S03's table recorded as a contract change, so a sign-off is answerable in the web, Telegram and MCP channels with no second escalation primitive. Cost is derived from `inference_call`, never stored (D23): `inference_call.caller_kind` gains `eval` and the table gains a nullable `eval_run_id` that references S19's run and never a `benchmark_run` id. The answer key is structurally unreachable \u2014 no view, export or agent tool carries `expected`, and `evals:approve` is absent from `AGENT_TOOLS` along with `eval_signoffs.*` and `eval_runs.start`.",
        "responsibilities": "The programme architect authors this retrospective set under the standing delegation; the Architecture Board reviews the Phase A\u2013D artefacts and the SoAW; the SRO is accountable for the capability and the tranche outcome; the eval author, a tenant member holding `evals:write`, builds and edits the instrument; an owner or admin holding `evals:approve` signs the inputs, the grading, the cost and the harness, and starts a full run; S12 owns the six screens the plan declares. The author of the pack is not the accepting role, so the separation of duties holds.",
        "retrospective": "This statement is authored on 2026-11-28 for the tranche-8 rework. No contemporaneous statement of architecture work exists: the delivery was recorded in the slice plan and its issues, and the project row stays active. The statement therefore records the terms the plan set, the decisions \u00a79 closes and the open questions \u00a710 leaves, and it names what the snapshot does and does not prove rather than implying a ceremonial review that never happened.",
        "scope": "In scope are the ten tables, the `approval.eval_id` column and its partial unique index, the thirty-three actions, the `evals:read`, `evals:write` and `evals:approve` scopes, the seven events, the four jobs (`eval.case.run`, `eval.run.tick`, `eval.reap`, `eval.prune`), the three built-in versioned prompts, and screens 15\u201320 declared so S12 cannot invent them. Out of scope are any UI built here, any model call of S19's own \u2014 the runner invokes a registered action and never reconstructs a request \u2014 model or embedding hosting, the hillclimb loop and cost search (S20), the benchmark instrument (S17/S18), absorbing `inference-router` or `billing_service`, and grading paths rather than outcomes for agentic subjects."
      },
      "created_at": "2026-11-29T21:38:57.873921+00:00",
      "id": "01a2293f-34dd-775d-9da4-522966296836",
      "kind": "statement_of_architecture_work",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Statement of Architecture Work \u2014 S19 Eval Builder (retrospective, 2026-11-28)",
      "updated_at": "2026-11-29T21:39:01.294809+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

```json
{
  "category": "statement-of-architecture-work",
  "count": 43,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-11-19T07:50:28.603416+00:00",
      "approved_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "body": {
        "acceptance_criteria": [
          "D1 \u2014 the artefact standard and repository: a catalog's entries are rows, an approved artefact is immutable and a supersede writes version 2, and a reuse link is searchable across plateaus.",
          "D2 \u2014 the Preliminary capability: the tailored profile names each phase's mandatory set by plateau, the board is a governance body row, and a maturity assessment carries all nine dimensions and a skills assessment all seven categories.",
          "D3 \u2014 the architecture project and phase gates: an approved artefact set and a live contract advance a phase, a draft artefact refuses the advance naming the artefact, and a contract change re-opens the gate.",
          "D4 \u2014 delivery compliance: a design gate without a live contract refuses, a superseded contract refuses naming its status, and one compliance level per review and a dated waiver without an owner are refused.",
          "D5 \u2014 change management: a review's exactly-one outcome is a change row or a kata candidate, and a review with no verdict cannot close the phase.",
          "D6 \u2014 the console surface: the Architecture destination renders its tabs from the live aggregates and each interaction records state."
        ],
        "assignment": "Deliver the TOGAF ADM capability as rows and actions in the one workspace: the artefact standard and repository, the Preliminary capability, the architecture project and its phase gates, delivery compliance, change management, and its console surface.",
        "responsibilities": "The programme architect (the maintainer sessions under the owner's authority) delivers and evidences each deliverable; the Architecture Board reviews and approves; the programme owner accepts the capability.",
        "scope": "The eleven tables of migration 0054 and the 26 architecture.* actions that expose them; the four ADM contract kinds; the seeded ten-type artefact standard; the Architecture Board; the maturity and skills baselines; and the Architecture capability screen (D6). The design is docs/plans/T9-architecture-capability.md."
      },
      "created_at": "2026-11-19T07:42:46.140382+00:00",
      "id": "01a1f2c2-0e1a-787f-9011-46b424d1ec71",
      "kind": "statement_of_architecture_work",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d35-7bd1-945d-cea12c5dfd6d",
      "requested_by": null,
      "status": "superseded",
      "superseded_by_id": "01a2023e-4e59-75ad-b2ab-fd7d014511d2",
      "supersedes_id": null,
      "title": "Statement of Architecture Work \u2014 the TOGAF ADM capability (T9)",
      "updated_at": "2026-11-22T07:52:45.884024+00:00",
      "version": 3
    },
    {
      "approval_id": "01a1fdd2-74eb-7fe3-a424-cdf02d021931",
      "approved_at": "2026-11-21T11:16:38.828544+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_criteria": "acceptance/programme/P0.toml is green against the live record at the published SHA",
        "assignment": "Rework the programme definition project P0 by the reconstituted MSP/TOGAF lifecycle (U5a, issue #526).",
        "delegation_ref": "01a1fb9f-ac2d-732d-b274-1079be3dd2b3",
        "manifest": "acceptance/programme/P0.toml",
        "responsibilities": {
          "approver": "conveyor-approver",
          "architecture board": "conveyor-architecture-board",
          "programme architect": "conveyor-e2e"
        },
        "retrospective": true,
        "scope": "the 21 programme-definition outputs, the charter and scope baseline, the benefit and governance baselines, the tranche-0 record and the closure review"
      },
      "created_at": "2026-11-21T11:16:21.046667+00:00",
      "id": "01a1fdd2-5041-7f80-8032-3305751d498c",
      "kind": "statement_of_architecture_work",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Statement of Architecture Work \u2014 P0 programme definition (retrospective, U5a)",
      "updated_at": "2026-11-21T11:16:38.828544+00:00",
      "version": 2
    },
    {
      "approval_id": "01a1ff2f-c76b-7bfe-b71a-a39294a95644",
      "approved_at": "2026-11-21T17:38:09.721121+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_criteria": "acceptance/programme/S01.toml is green against the live record at the published SHA; the decision record marks the unmeasured values not recoverable.",
        "assignment": "Rework the UI-stack spike by the reconstituted lifecycle (U5a, #526); the decision itself was made 2026-11-08.",
        "manifest": "acceptance/programme/S01.toml",
        "responsibilities": {
          "approver": "conveyor-approver",
          "architecture board": "conveyor-architecture-board",
          "programme architect": "conveyor-e2e"
        },
        "retrospective": true,
        "scope": "ADR 0001 and its measured table: interaction TTI, bundle, first render, drag frames, SSE\u2192DOM, memory, cold build and auth."
      },
      "created_at": "2026-11-21T17:36:38.122067+00:00",
      "id": "01a1ff2e-7974-74cd-be6d-377e3c0071a4",
      "kind": "statement_of_architecture_work",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d27-724c-9bae-af96b2d926b1",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Statement of Architecture Work \u2014 S01 (retrospective, 2026-11-21)",
      "updated_at": "2026-11-21T17:38:09.721121+00:00",
      "version": 2
    },
    {
      "approval_id": "01a1ff37-f693-7336-8c6d-fe98f6f5c7b7",
      "approved_at": "2026-11-21T17:47:05.975622+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_criteria": "acceptance/programme/S00.toml is green against the live record at the published SHA; the inventory's 244 dropped rows are the gate's evidence.",
        "assignment": "Rework the usage inventory project by the reconstituted lifecycle (U5a, #526); the inventory itself was delivered 2026-11-07/08.",
        "manifest": "acceptance/programme/S00.toml",
        "responsibilities": {
          "approver": "conveyor-approver",
          "architecture board": "conveyor-architecture-board",
          "programme architect": "conveyor-e2e"
        },
        "retrospective": true,
        "scope": "The 1,300-row parity inventory: 218 used, 295 rare, 543 unused, 244 dropped, across fr (798), RM (314), Planka (96) and n8n (92)."
      },
      "created_at": "2026-11-21T17:46:54.771712+00:00",
      "id": "01a1ff37-e240-779b-aab5-74a3fa86ecad",
      "kind": "statement_of_architecture_work",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Statement of Architecture Work \u2014 S00 (retrospective, 2026-11-21)",
      "updated_at": "2026-11-21T17:47:05.975622+00:00",
      "version": 2
    },
    {
      "approval_id": "01a1ff3c-8f0f-7326-b8a7-2de4d2eb6597",
      "approved_at": "2026-11-21T17:52:06.626934+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_criteria": "Four, each with its check: (1) the public site renders the programme from Postgres \u2014 `data/snapshot.js` carries the programme's rows and the public sidebar names it only when the snapshot does (#470, 7d4e0d27); (2) a published output appears at its stable URL \u2014 165 committed output pages, every one named by `docs/design/docs/outputs.js` (#516, 06ba0fe3); (3) signed out there is no API request and no write control \u2014 `node docs/design/scripts/check-console.cjs`; (4) the pack's claims are checked like code \u2014 `build-coverage.py --check`, `build-docs.py --check` and the surface checks in the `design-pack` job of `.github/workflows/ci-public.yml`. The project's own gate is `acceptance/programme/DESIGN-PUBLISH.toml`.",
        "assignment": "Deliver to the programme owner, the Architecture Board and every outside reader the published studio design pack that makes the SPEC_V2 operating model readable and challengeable from a browser, and keep it live from the application image. This is the Phase A architecture work of a programme-level project in tranche 0, held to `docs/design/STUDIO-SPEC.md`. Recorded retrospectively on 2026-11-21: the pack was built and published by units #32, #33, #36, #37, #89, #97, #103 and #149, all closed.",
        "manifest": "acceptance/programme/DESIGN-PUBLISH.toml",
        "responsibilities": {
          "approver": "conveyor-approver",
          "architecture board": "conveyor-architecture-board",
          "programme architect": "conveyor-e2e"
        },
        "retrospective": true,
        "scope": "The Phase A artefact set at plateau psa \u2014 stakeholder map (matrix), driver/goal/objective catalog, requirements catalog and solution concept (diagram) \u2014 with the Phase B\u2013D catalogues: business capability map, data entity catalog and technology standards. The published surfaces: `studio.html` offline, `https://conveyor.nonagentic.ai/design/` from the app image, `/design/data/snapshot.js` read from the tenant's rows, and `/design/docs/output-<id>.html` for every published output. Out of scope: any V2 backend aggregate, any signed-out write path, and the retired homepage mirror."
      },
      "created_at": "2026-11-21T17:51:55.933191+00:00",
      "id": "01a1ff3c-7aad-7dda-820e-1c7d85fe70a8",
      "kind": "statement_of_architecture_work",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d39-7414-b43c-450de170ffe1",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Statement of Architecture Work \u2014 DESIGN-PUBLISH: the published studio design pack",
      "updated_at": "2026-11-21T17:52:06.626934+00:00",
      "version": 2
    },
    {
      "approval_id": "01a1ff41-2c98-7646-b835-7c7a96e1ca6e",
      "approved_at": "2026-11-21T17:57:08.762631+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_criteria": "The manifest `acceptance/programme/SPEC-V2.toml` is green: the closure review exists, every declared closure output (`evidence`, `closure-review`) is published, and the project re-closes through the one gate decided by an approver other than its requester. The Phase-G compliance review records exactly one standard level against this contract and cites the published standing delegation. The seven A\u2013D artefacts are approved rows with their entries; no outcome-level claim substitutes for them.",
        "assignment": "Produce and publish SPEC V2 as the programme's adopted operating model, and prove it through the programme's executable acceptance. The work is the document and its decision set \u2014 `docs/SPEC_V2.md`, decisions D28\u2013D63 \u2014 with the ownership, organisational, work, decision, tool and rigour models it defines. This Statement of Architecture Work is recorded retrospectively on 2026-11-21 for the tranche-0 rework (issue #526) under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; the project's real, contemporaneous statement was never recorded and is not recoverable.",
        "manifest": "acceptance/programme/SPEC-V2.toml",
        "responsibilities": {
          "approver": "conveyor-approver",
          "architecture board": "conveyor-architecture-board",
          "programme architect": "conveyor-e2e"
        },
        "retrospective": true,
        "scope": "The V2 document and its decisions, and the phase A\u2013D architecture artefacts this contract governs: the stakeholder map, the driver/goal/objective catalog, the requirements catalog and the solution concept (phase A); the business capability map (phase B); the data entity/data component catalog (phase C); the technology standards catalog (phase D). Not in scope: V1's S-slices (not re-opened), the V2 delivery slices T0\u2013T17 (their own projects), and `docs/SPEC_LEGACY_KAG.md` (D54)."
      },
      "created_at": "2026-11-21T17:56:58.859998+00:00",
      "id": "01a1ff41-19f9-77bb-aa4a-f416f0d758e3",
      "kind": "statement_of_architecture_work",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d39-7f3b-bd04-211f7dfe1e50",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Statement of Architecture Work \u2014 SPEC-V2, the organisational operating model (retrospective, 2026-11-21)",
      "updated_at": "2026-11-21T17:57:08.762631+00:00",
      "version": 2
    },
    {
      "approval_id": "01a1ff45-c6f7-7a7d-ab9f-0c9c8293147e",
      "approved_at": "2026-11-21T18:02:10.160888+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_criteria": "acceptance/programme/T0.toml is green against the live record at the published SHA: a job is created, a release is published, a binding pins its hash, a run on a retired binding refuses 409 job_binding_stale, no concept has two stores, and a test-only third executor kind registers without editing the run path. The A\u2013D set is approved, the delivery contract is live and board-approved, the Phase-G review cites the published standing delegation, and the closure gate is decided by an approver other than its requester.",
        "assignment": "Rework the V2 slice T0 (SPEC_V2 \u00a712, issue #34) by the reconstituted TOGAF/MSP lifecycle: produce and publish the Phase A\u2013D mandatory artefacts, the charter and the delivery contract, the Phase-G compliance review and the closure review, declare the closure outputs and re-close through the one gate.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/T0.toml",
        "responsibilities": {
          "approver": "conveyor-approver",
          "architecture board": "conveyor-architecture-board",
          "programme architect": "conveyor-e2e"
        },
        "retrospective": true,
        "scope": "the model and its invariants (SPEC_V2 \u00a73 P1\u2013P11, \u00a74.1\u2013\u00a74.6, \u00a710.1, \u00a710.3): the organisation spine \u2014 industry, ordered departments, job_catalogue, the immutable job_release and the tenant-scoped job_binding; the decision-ladder types; and the internal Executor contract. The action contracts are those the registry serves and served-spec.lock.json pins. Execution behaviour is T2; the plan spine is T1; the tool platform is T13."
      },
      "created_at": "2026-11-21T18:02:00.126911+00:00",
      "id": "01a1ff45-b2ce-7276-8a88-cf3d744e7976",
      "kind": "statement_of_architecture_work",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d32-7734-98da-fb7f1e2386c7",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Statement of Architecture Work \u2014 T0 Model and contracts (retrospective, U5a)",
      "updated_at": "2026-11-21T18:02:10.160888+00:00",
      "version": 2
    },
    {
      "approval_id": "01a1ff84-57c3-7f67-9229-94bf0188732d",
      "approved_at": "2026-11-21T19:10:30.370289+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_criteria": "acceptance/programme/S02.toml is green against the published snapshot at the recorded SHA, with the S2 gate proven: two tenants isolated including RLS, and login works. The long-job lease/recovery proof under two workers was issue #2's P2; it is proved by `apps/server/tests/jobs_lease_two_workers.rs` at d367a4a9, and issue #2 closes with the lane PR.",
        "assignment": "Rework the delivered S02 skeleton by the reconstituted MSP/TOGAF lifecycle (U5a, issue #526, tranche 1), recording the A\u2013D artefacts, the delivery contract and the Phase-G compliance review, and closing the project once the long-job proof issue #2 named is landed in this batch.",
        "responsibilities": {
          "approver": "conveyor-approver",
          "architecture board": "conveyor-architecture-board",
          "programme architect": "conveyor-e2e"
        },
        "retrospective": true,
        "scope": "The ten-member workspace and one `conveyor` binary delivered by S02: eleven platform tables in `migrations/0001_platform.sql`, forced RLS on the nine tenant-owned tables, OIDC and development authentication, the fail-closed `app_licence` gate, the fenced job runner, the replaying `/api/events` stream, and the declared `shell/login` surface for S12."
      },
      "created_at": "2026-11-21T19:10:20.569282+00:00",
      "id": "01a1ff84-4425-75d9-8772-08e09cf71069",
      "kind": "statement_of_architecture_work",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d27-7b45-abb5-bf851a4c3d4a",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Statement of Architecture Work \u2014 S02 Skeleton (retrospective, 2026-11-21)",
      "updated_at": "2026-11-21T19:10:30.370289+00:00",
      "version": 2
    },
    {
      "approval_id": "01a1ff89-1794-79d0-8707-f7614987ee7c",
      "approved_at": "2026-11-21T19:15:42.114015+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_criteria": "The SPEC_V2 \u00a712 T1 gate: one project with a baseline, a change request and a refused self-approval; WSJF recomputes from inputs; the portfolio view lists the in-flight set; a dependency cycle is refused; a benefit profile without baseline, target, method or owner is refused; a benefit-map edge names its five levels. The ten issue-#72 scenarios are proved by the named real-Postgres tests in crates/actions/tests/plan_spine.rs and crates/api/tests/approval_dual.rs; the rework's acceptance instrument is acceptance/programme/T1.toml. The A\u2013D set is approved, the delivery contract is live and board-approved, the Phase-G review cites the standing delegation, and the closure gate is decided by an approver other than its requester.",
        "assignment": "Rework the V2 slice T1 (SPEC_V2 \u00a712, issue #72) by the reconstituted TOGAF/MSP lifecycle: produce and publish the seven mandatory Phase A\u2013D artefacts, the charter and the delivery contract, take the project baseline with the one WBS deliverable, record the Phase-G compliance review, publish the project's expected outputs (`project-brief`, `evidence`) and the closure review, and re-close through the one gate.",
        "responsibilities": {
          "approver": "conveyor-approver",
          "architecture board": "conveyor-architecture-board",
          "programme architect": "conveyor-e2e"
        },
        "retrospective": true,
        "scope": "the plan spine and programme-definition rows of SPEC_V2 \u00a712: wbs_node, project_baseline, project_register_item, project_dependency, programme_cadence, programme_tranche, benefit_profile, benefit_link, benefit_transition, stakeholder_profile, programme_baseline, and the widened governed_asset kinds; the spine action families; and the requester/executor exclusion in approvals.decide. Out of scope: the decision ladder (T2), the PM job (T3), cadence materialisation and PI planning and the benefits-realization procedure (T10), metrics (T11), and any migration of V1's outline tree."
      },
      "created_at": "2026-11-21T19:15:31.506201+00:00",
      "id": "01a1ff89-02bd-7b6d-902e-ffa5902cc7f5",
      "kind": "statement_of_architecture_work",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d32-7c81-8365-371217d16ef7",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Statement of Architecture Work \u2014 T1 Plan spine (retrospective, U5a)",
      "updated_at": "2026-11-21T19:15:42.114015+00:00",
      "version": 2
    },
    {
      "approval_id": "01a1ff8d-b4cd-74f9-9f32-2b9f6cae33cd",
      "approved_at": "2026-11-21T19:20:43.741951+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_criteria": "acceptance/programme/T11.toml is green against the published snapshot at the re-close: every metric and every metering level recomputes from rows; the reconciliation with billing_service is exact at six decimals or opens an incident; a C0\u2013C5 level moves only when the measured evidence crosses its recorded threshold, naming that threshold version; a gate that never refused is flagged. The A\u2013D set is approved, the delivery contract is live and board-approved, the Phase-G review cites the published standing delegation, and the closure gate is decided by an approver other than its requester.",
        "assignment": "Rework the V2 slice T11 (SPEC_V2 \u00a77.5, \u00a710.4, \u00a712; issues #84 and #458) by the reconstituted TOGAF/MSP lifecycle: produce and approve the Phase A\u2013D mandatory artefacts, this Statement of Architecture Work, the delivery contract, the Phase-G compliance review and the closure review; publish the declared outputs; and re-close the project through the one gate.",
        "responsibilities": {
          "approver": "conveyor-approver",
          "architecture board": "conveyor-architecture-board",
          "programme architect": "conveyor-e2e"
        },
        "retrospective": true,
        "scope": "The metrics, metering and maturity capability delivered by #84 (commit 183f5111, 2026-11-19) and the live Metering screen delivered by #458 (commit 0a8a6e95, 2026-11-20): migration 0059_metrics.sql, crates/domain/src/metrics.rs, crates/store/src/metrics.rs, crates/actions/src/metrics/mod.rs, the eight metrics actions, the billing.summary reconciliation input, the incident card type, the served-spec lock and the console screen. Charging, eval/benchmark-ledger quality metrics, knowledge metrics without ledgers and per-tool health are out of scope."
      },
      "created_at": "2026-11-21T19:20:34.079029+00:00",
      "id": "01a1ff8d-a0ad-7a91-b026-d9a2575daa3f",
      "kind": "statement_of_architecture_work",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d36-782b-8b18-ff07a64dedbe",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Statement of Architecture Work \u2014 T11 Metrics, metering and maturity (retrospective, 2026-11-21)",
      "updated_at": "2026-11-21T19:20:43.741951+00:00",
      "version": 2
    },
    {
      "approval_id": "01a2005a-8c6e-708a-84df-ab16d175072e",
      "approved_at": "2026-11-21T23:04:28.797665+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_criteria": "The SPEC_V2 \u00a712 T2 gate: one audit shape across a rule, a laya and a human decision; a tenant refinement changes a threshold without a code change; every decision pins the refinement and laya-config versions it read; and a generated draft cannot transition a card. The first three are proved by named tests in `crates/actions/tests/decision_ladder.rs`; the fourth is proved on the `ladder.apply_draft` and `documents.update` paths only, and is refuted on the `documents.compose` create path by v1-t2-1. The rework's acceptance instrument is `acceptance/programme/T2.toml`. The A\u2013D set and this contract are board-approved, and the Phase-G review cites the standing delegation and records the compliance level non_conformant.",
        "assignment": "Rework the V2 slice T2 (SPEC_V2 \u00a77 and \u00a712, issue #73) by the reconstituted TOGAF/MSP lifecycle: produce and publish the seven mandatory Phase A\u2013D artefacts, the charter, this Statement of Architecture Work and the delivery contract, record the project's one WBS deliverable, take the Phase-G compliance review against the \u00a712 gate, and publish the project's expected outputs (`project-brief`, `evidence`). The project remains ACTIVE in this pass: v1-t2-1 (a generated draft can be attached by `documents.compose` with no gate) blocks the fourth gate clause, so no closure is attempted.",
        "responsibilities": {
          "approver": "conveyor-approver",
          "architecture board": "conveyor-architecture-board",
          "programme architect": "conveyor-e2e"
        },
        "retrospective": true,
        "scope": "the decision ladder and generation split of SPEC_V2 \u00a77: the `decision` write shape and its three rungs; `decision_option`, `decision_policy`, `decision_policy_refinement` and `laya_inference_config`; the `ladder.*`, `decision_policies.*`, `refinements.*` and `laya_configs.*` actions; the human gate and the `draft.apply` gate; and the real-Postgres acceptance suites `decision_ladder.rs` and `ladder_human_gate.rs`. Out of scope: the PM job (T3), the tool platform (T13), metrics and metering (T11), T10 cadence work, the S15 judge's laya call, and the ADR board's `decisions.*` family."
      },
      "created_at": "2026-11-21T23:04:18.681795+00:00",
      "id": "01a2005a-7886-7f2d-9b49-53d174544ee9",
      "kind": "statement_of_architecture_work",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d33-7282-b7b0-6dde32c38ab1",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Statement of Architecture Work \u2014 T2 Decision ladder (retrospective, U5a)",
      "updated_at": "2026-11-21T23:04:28.797665+00:00",
      "version": 2
    },
    {
      "approval_id": "01a20061-d19f-7269-9f5c-113f3aeb0001",
      "approved_at": "2026-11-21T23:12:26.539242+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_criteria": "The SPEC \u00a78 S3 gate: proptest on transitions and schema review. Property (a) \u2014 no transition leaves list.kind and archived_at contradictory, proved by board.rs::archived_implies_the_card_sits_in_an_archive_list and ::restore_off_a_non_archive_list_is_an_error. Property (b) \u2014 claim not granted twice without release or expiry, proved as tested by claim_race.rs::thirty_two_racers_get_exactly_one_grant_and_the_fence_is_monotonic, with the lease-exclusivity half recorded as the P1 package v1-s03-1. Property (c) \u2014 one pending approval per (run, gate), proved by approval_race.rs::sixteen_racers_create_exactly_one_pending_approval. Property (d) \u2014 terminal run and dense revision, proved by transitions.rs::a_terminal_run_rejects_every_transition_and_a_revision_is_dense. Tenant isolation is proved by rls_domain.rs::the_fourteen_domain_tables_isolate_runtime_owner_and_superuser. The schema review against data-arch \u00a72.3/\u00a72.4 admits the P2 package v1-s03-2. The rework's acceptance instrument is acceptance/programme/S03.toml; the closure gate is decided by an approver other than its requester.",
        "assignment": "Rework the V1 slice S03 (SPEC \u00a76, \u00a78 S3) by the reconstituted TOGAF/MSP lifecycle: produce and publish the seven mandatory Phase A\u2013D artefacts, the charter and the delivery contract, take the project baseline with the one WBS deliverable, record the Phase-G compliance review, publish the project's expected outputs (`project-brief`, `evidence`) and the closure review, and re-close through the one gate on the P0-only gate.",
        "responsibilities": {
          "approver": "conveyor-approver",
          "architecture board": "conveyor-architecture-board",
          "programme architect": "conveyor-e2e"
        },
        "retrospective": true,
        "scope": "the baseline domain of SPEC \u00a75.3 and \u00a76: the fourteen tables of migrations/0002_domain.sql (programme, project, board, list, card_type, card, run, approval, approval_decision, governed_asset, trace_link, catalogue_entry, revision, andon_state), the may_move matrix and the run/approval/asset state machines, the store `_tx` modules with TenantId, and the catalogue_entry.kind vocabulary. Out of scope: every route and action (S04\u2013S06), the board satellites (S05), channels and delivery (S06), outlines, quality and project_request (S07), models, views and portfolio registers (S08), documents and secrets (S09), conversations (S10), procedures (S11), workflow (S13) and the capability columns (S15)."
      },
      "created_at": "2026-11-21T23:12:15.079018+00:00",
      "id": "01a20061-bd73-7a89-b08c-bd8b867eb061",
      "kind": "statement_of_architecture_work",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d28-743b-86c7-0d0698ed69c1",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Statement of Architecture Work \u2014 S03 Domain and schema (retrospective, 2026-11-21)",
      "updated_at": "2026-11-21T23:12:26.539242+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Responsibilities

Who does the work and who accepts it.

```json
{
  "category": "statement-of-architecture-work",
  "count": 1,
  "rows": [
    {
      "approval_id": "01a2293f-3bdd-7a56-907f-1945ad07614f",
      "approved_at": "2026-11-29T21:39:01.294809+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_criteria": "The gate is the plan's \u00a77 twelve-step sequence: ten tables row-level-security forced and migration 0026 present in `_sqlx_migrations`; a second pending sign-off refused by `uq_appr_eval_pending`; no run without both sign-offs, with the refusal naming the missing gate and an edit voiding a decided sign-off whose artifact digest no longer matches; the subject input type carrying no `expected` bytes; the held-out wall enforced by access rather than by a prompt; a failed attempt unable to occupy its `(case, rep)` slot; cost derived with a negative column count asserting no eval table has a cost column; the oracle \u2248100% and null \u22480% controls plus the judge's three known negatives; the variant grammar, the grade-object shape and the label length enforced as database invariants; no answer-key or sign-off action machine-reachable; the served surface matching `served-spec.lock.json`; and the whole suite under fmt and clippy. `acceptance/programme/S19.toml` is the manifest that carries this gate.",
        "assignment": "The architecture work assigns S19 the eval instrument as a product surface: ten eval tables, a frozen `eval_version` under one digest, cases with a write-only `expected`, metrics with a declared grader kind, two literal sign-off pauses, a per-case driver that invokes through the action engine, four graders, a recomputable report and a construction audit. The work replaces the skill's file layout \u2014 `results.jsonl`, `traces/` and `report.html` under `.claude/hillclimb/<flow>/` \u2014 with rows: the rows are the record, the files are the export. The statement is retrospective, describing the assignment the plan set and the state the 2026-11-28 snapshot carries.",
        "contract": "The contract commits to one invocation path \u2014 the runner calls a registered action through S04's engine and never builds a model request of its own \u2014 and to one model call, S10's `completions.create` against `inference-router`. Sign-offs are S06 `approval` rows with a nullable `eval_id` and their own partial unique index, an additive ALTER on S03's table recorded as a contract change, so a sign-off is answerable in the web, Telegram and MCP channels with no second escalation primitive. Cost is derived from `inference_call`, never stored (D23): `inference_call.caller_kind` gains `eval` and the table gains a nullable `eval_run_id` that references S19's run and never a `benchmark_run` id. The answer key is structurally unreachable \u2014 no view, export or agent tool carries `expected`, and `evals:approve` is absent from `AGENT_TOOLS` along with `eval_signoffs.*` and `eval_runs.start`.",
        "responsibilities": "The programme architect authors this retrospective set under the standing delegation; the Architecture Board reviews the Phase A\u2013D artefacts and the SoAW; the SRO is accountable for the capability and the tranche outcome; the eval author, a tenant member holding `evals:write`, builds and edits the instrument; an owner or admin holding `evals:approve` signs the inputs, the grading, the cost and the harness, and starts a full run; S12 owns the six screens the plan declares. The author of the pack is not the accepting role, so the separation of duties holds.",
        "retrospective": "This statement is authored on 2026-11-28 for the tranche-8 rework. No contemporaneous statement of architecture work exists: the delivery was recorded in the slice plan and its issues, and the project row stays active. The statement therefore records the terms the plan set, the decisions \u00a79 closes and the open questions \u00a710 leaves, and it names what the snapshot does and does not prove rather than implying a ceremonial review that never happened.",
        "scope": "In scope are the ten tables, the `approval.eval_id` column and its partial unique index, the thirty-three actions, the `evals:read`, `evals:write` and `evals:approve` scopes, the seven events, the four jobs (`eval.case.run`, `eval.run.tick`, `eval.reap`, `eval.prune`), the three built-in versioned prompts, and screens 15\u201320 declared so S12 cannot invent them. Out of scope are any UI built here, any model call of S19's own \u2014 the runner invokes a registered action and never reconstructs a request \u2014 model or embedding hosting, the hillclimb loop and cost search (S20), the benchmark instrument (S17/S18), absorbing `inference-router` or `billing_service`, and grading paths rather than outcomes for agentic subjects."
      },
      "created_at": "2026-11-29T21:38:57.873921+00:00",
      "id": "01a2293f-34dd-775d-9da4-522966296836",
      "kind": "statement_of_architecture_work",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Statement of Architecture Work \u2014 S19 Eval Builder (retrospective, 2026-11-28)",
      "updated_at": "2026-11-29T21:39:01.294809+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

```json
{
  "category": "statement-of-architecture-work",
  "count": 43,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-11-19T07:50:28.603416+00:00",
      "approved_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "body": {
        "acceptance_criteria": [
          "D1 \u2014 the artefact standard and repository: a catalog's entries are rows, an approved artefact is immutable and a supersede writes version 2, and a reuse link is searchable across plateaus.",
          "D2 \u2014 the Preliminary capability: the tailored profile names each phase's mandatory set by plateau, the board is a governance body row, and a maturity assessment carries all nine dimensions and a skills assessment all seven categories.",
          "D3 \u2014 the architecture project and phase gates: an approved artefact set and a live contract advance a phase, a draft artefact refuses the advance naming the artefact, and a contract change re-opens the gate.",
          "D4 \u2014 delivery compliance: a design gate without a live contract refuses, a superseded contract refuses naming its status, and one compliance level per review and a dated waiver without an owner are refused.",
          "D5 \u2014 change management: a review's exactly-one outcome is a change row or a kata candidate, and a review with no verdict cannot close the phase.",
          "D6 \u2014 the console surface: the Architecture destination renders its tabs from the live aggregates and each interaction records state."
        ],
        "assignment": "Deliver the TOGAF ADM capability as rows and actions in the one workspace: the artefact standard and repository, the Preliminary capability, the architecture project and its phase gates, delivery compliance, change management, and its console surface.",
        "responsibilities": "The programme architect (the maintainer sessions under the owner's authority) delivers and evidences each deliverable; the Architecture Board reviews and approves; the programme owner accepts the capability.",
        "scope": "The eleven tables of migration 0054 and the 26 architecture.* actions that expose them; the four ADM contract kinds; the seeded ten-type artefact standard; the Architecture Board; the maturity and skills baselines; and the Architecture capability screen (D6). The design is docs/plans/T9-architecture-capability.md."
      },
      "created_at": "2026-11-19T07:42:46.140382+00:00",
      "id": "01a1f2c2-0e1a-787f-9011-46b424d1ec71",
      "kind": "statement_of_architecture_work",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d35-7bd1-945d-cea12c5dfd6d",
      "requested_by": null,
      "status": "superseded",
      "superseded_by_id": "01a2023e-4e59-75ad-b2ab-fd7d014511d2",
      "supersedes_id": null,
      "title": "Statement of Architecture Work \u2014 the TOGAF ADM capability (T9)",
      "updated_at": "2026-11-22T07:52:45.884024+00:00",
      "version": 3
    },
    {
      "approval_id": "01a1fdd2-74eb-7fe3-a424-cdf02d021931",
      "approved_at": "2026-11-21T11:16:38.828544+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_criteria": "acceptance/programme/P0.toml is green against the live record at the published SHA",
        "assignment": "Rework the programme definition project P0 by the reconstituted MSP/TOGAF lifecycle (U5a, issue #526).",
        "delegation_ref": "01a1fb9f-ac2d-732d-b274-1079be3dd2b3",
        "manifest": "acceptance/programme/P0.toml",
        "responsibilities": {
          "approver": "conveyor-approver",
          "architecture board": "conveyor-architecture-board",
          "programme architect": "conveyor-e2e"
        },
        "retrospective": true,
        "scope": "the 21 programme-definition outputs, the charter and scope baseline, the benefit and governance baselines, the tranche-0 record and the closure review"
      },
      "created_at": "2026-11-21T11:16:21.046667+00:00",
      "id": "01a1fdd2-5041-7f80-8032-3305751d498c",
      "kind": "statement_of_architecture_work",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Statement of Architecture Work \u2014 P0 programme definition (retrospective, U5a)",
      "updated_at": "2026-11-21T11:16:38.828544+00:00",
      "version": 2
    },
    {
      "approval_id": "01a1ff2f-c76b-7bfe-b71a-a39294a95644",
      "approved_at": "2026-11-21T17:38:09.721121+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_criteria": "acceptance/programme/S01.toml is green against the live record at the published SHA; the decision record marks the unmeasured values not recoverable.",
        "assignment": "Rework the UI-stack spike by the reconstituted lifecycle (U5a, #526); the decision itself was made 2026-11-08.",
        "manifest": "acceptance/programme/S01.toml",
        "responsibilities": {
          "approver": "conveyor-approver",
          "architecture board": "conveyor-architecture-board",
          "programme architect": "conveyor-e2e"
        },
        "retrospective": true,
        "scope": "ADR 0001 and its measured table: interaction TTI, bundle, first render, drag frames, SSE\u2192DOM, memory, cold build and auth."
      },
      "created_at": "2026-11-21T17:36:38.122067+00:00",
      "id": "01a1ff2e-7974-74cd-be6d-377e3c0071a4",
      "kind": "statement_of_architecture_work",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d27-724c-9bae-af96b2d926b1",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Statement of Architecture Work \u2014 S01 (retrospective, 2026-11-21)",
      "updated_at": "2026-11-21T17:38:09.721121+00:00",
      "version": 2
    },
    {
      "approval_id": "01a1ff37-f693-7336-8c6d-fe98f6f5c7b7",
      "approved_at": "2026-11-21T17:47:05.975622+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_criteria": "acceptance/programme/S00.toml is green against the live record at the published SHA; the inventory's 244 dropped rows are the gate's evidence.",
        "assignment": "Rework the usage inventory project by the reconstituted lifecycle (U5a, #526); the inventory itself was delivered 2026-11-07/08.",
        "manifest": "acceptance/programme/S00.toml",
        "responsibilities": {
          "approver": "conveyor-approver",
          "architecture board": "conveyor-architecture-board",
          "programme architect": "conveyor-e2e"
        },
        "retrospective": true,
        "scope": "The 1,300-row parity inventory: 218 used, 295 rare, 543 unused, 244 dropped, across fr (798), RM (314), Planka (96) and n8n (92)."
      },
      "created_at": "2026-11-21T17:46:54.771712+00:00",
      "id": "01a1ff37-e240-779b-aab5-74a3fa86ecad",
      "kind": "statement_of_architecture_work",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Statement of Architecture Work \u2014 S00 (retrospective, 2026-11-21)",
      "updated_at": "2026-11-21T17:47:05.975622+00:00",
      "version": 2
    },
    {
      "approval_id": "01a1ff3c-8f0f-7326-b8a7-2de4d2eb6597",
      "approved_at": "2026-11-21T17:52:06.626934+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_criteria": "Four, each with its check: (1) the public site renders the programme from Postgres \u2014 `data/snapshot.js` carries the programme's rows and the public sidebar names it only when the snapshot does (#470, 7d4e0d27); (2) a published output appears at its stable URL \u2014 165 committed output pages, every one named by `docs/design/docs/outputs.js` (#516, 06ba0fe3); (3) signed out there is no API request and no write control \u2014 `node docs/design/scripts/check-console.cjs`; (4) the pack's claims are checked like code \u2014 `build-coverage.py --check`, `build-docs.py --check` and the surface checks in the `design-pack` job of `.github/workflows/ci-public.yml`. The project's own gate is `acceptance/programme/DESIGN-PUBLISH.toml`.",
        "assignment": "Deliver to the programme owner, the Architecture Board and every outside reader the published studio design pack that makes the SPEC_V2 operating model readable and challengeable from a browser, and keep it live from the application image. This is the Phase A architecture work of a programme-level project in tranche 0, held to `docs/design/STUDIO-SPEC.md`. Recorded retrospectively on 2026-11-21: the pack was built and published by units #32, #33, #36, #37, #89, #97, #103 and #149, all closed.",
        "manifest": "acceptance/programme/DESIGN-PUBLISH.toml",
        "responsibilities": {
          "approver": "conveyor-approver",
          "architecture board": "conveyor-architecture-board",
          "programme architect": "conveyor-e2e"
        },
        "retrospective": true,
        "scope": "The Phase A artefact set at plateau psa \u2014 stakeholder map (matrix), driver/goal/objective catalog, requirements catalog and solution concept (diagram) \u2014 with the Phase B\u2013D catalogues: business capability map, data entity catalog and technology standards. The published surfaces: `studio.html` offline, `https://conveyor.nonagentic.ai/design/` from the app image, `/design/data/snapshot.js` read from the tenant's rows, and `/design/docs/output-<id>.html` for every published output. Out of scope: any V2 backend aggregate, any signed-out write path, and the retired homepage mirror."
      },
      "created_at": "2026-11-21T17:51:55.933191+00:00",
      "id": "01a1ff3c-7aad-7dda-820e-1c7d85fe70a8",
      "kind": "statement_of_architecture_work",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d39-7414-b43c-450de170ffe1",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Statement of Architecture Work \u2014 DESIGN-PUBLISH: the published studio design pack",
      "updated_at": "2026-11-21T17:52:06.626934+00:00",
      "version": 2
    },
    {
      "approval_id": "01a1ff41-2c98-7646-b835-7c7a96e1ca6e",
      "approved_at": "2026-11-21T17:57:08.762631+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_criteria": "The manifest `acceptance/programme/SPEC-V2.toml` is green: the closure review exists, every declared closure output (`evidence`, `closure-review`) is published, and the project re-closes through the one gate decided by an approver other than its requester. The Phase-G compliance review records exactly one standard level against this contract and cites the published standing delegation. The seven A\u2013D artefacts are approved rows with their entries; no outcome-level claim substitutes for them.",
        "assignment": "Produce and publish SPEC V2 as the programme's adopted operating model, and prove it through the programme's executable acceptance. The work is the document and its decision set \u2014 `docs/SPEC_V2.md`, decisions D28\u2013D63 \u2014 with the ownership, organisational, work, decision, tool and rigour models it defines. This Statement of Architecture Work is recorded retrospectively on 2026-11-21 for the tranche-0 rework (issue #526) under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; the project's real, contemporaneous statement was never recorded and is not recoverable.",
        "manifest": "acceptance/programme/SPEC-V2.toml",
        "responsibilities": {
          "approver": "conveyor-approver",
          "architecture board": "conveyor-architecture-board",
          "programme architect": "conveyor-e2e"
        },
        "retrospective": true,
        "scope": "The V2 document and its decisions, and the phase A\u2013D architecture artefacts this contract governs: the stakeholder map, the driver/goal/objective catalog, the requirements catalog and the solution concept (phase A); the business capability map (phase B); the data entity/data component catalog (phase C); the technology standards catalog (phase D). Not in scope: V1's S-slices (not re-opened), the V2 delivery slices T0\u2013T17 (their own projects), and `docs/SPEC_LEGACY_KAG.md` (D54)."
      },
      "created_at": "2026-11-21T17:56:58.859998+00:00",
      "id": "01a1ff41-19f9-77bb-aa4a-f416f0d758e3",
      "kind": "statement_of_architecture_work",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d39-7f3b-bd04-211f7dfe1e50",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Statement of Architecture Work \u2014 SPEC-V2, the organisational operating model (retrospective, 2026-11-21)",
      "updated_at": "2026-11-21T17:57:08.762631+00:00",
      "version": 2
    },
    {
      "approval_id": "01a1ff45-c6f7-7a7d-ab9f-0c9c8293147e",
      "approved_at": "2026-11-21T18:02:10.160888+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_criteria": "acceptance/programme/T0.toml is green against the live record at the published SHA: a job is created, a release is published, a binding pins its hash, a run on a retired binding refuses 409 job_binding_stale, no concept has two stores, and a test-only third executor kind registers without editing the run path. The A\u2013D set is approved, the delivery contract is live and board-approved, the Phase-G review cites the published standing delegation, and the closure gate is decided by an approver other than its requester.",
        "assignment": "Rework the V2 slice T0 (SPEC_V2 \u00a712, issue #34) by the reconstituted TOGAF/MSP lifecycle: produce and publish the Phase A\u2013D mandatory artefacts, the charter and the delivery contract, the Phase-G compliance review and the closure review, declare the closure outputs and re-close through the one gate.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/T0.toml",
        "responsibilities": {
          "approver": "conveyor-approver",
          "architecture board": "conveyor-architecture-board",
          "programme architect": "conveyor-e2e"
        },
        "retrospective": true,
        "scope": "the model and its invariants (SPEC_V2 \u00a73 P1\u2013P11, \u00a74.1\u2013\u00a74.6, \u00a710.1, \u00a710.3): the organisation spine \u2014 industry, ordered departments, job_catalogue, the immutable job_release and the tenant-scoped job_binding; the decision-ladder types; and the internal Executor contract. The action contracts are those the registry serves and served-spec.lock.json pins. Execution behaviour is T2; the plan spine is T1; the tool platform is T13."
      },
      "created_at": "2026-11-21T18:02:00.126911+00:00",
      "id": "01a1ff45-b2ce-7276-8a88-cf3d744e7976",
      "kind": "statement_of_architecture_work",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d32-7734-98da-fb7f1e2386c7",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Statement of Architecture Work \u2014 T0 Model and contracts (retrospective, U5a)",
      "updated_at": "2026-11-21T18:02:10.160888+00:00",
      "version": 2
    },
    {
      "approval_id": "01a1ff84-57c3-7f67-9229-94bf0188732d",
      "approved_at": "2026-11-21T19:10:30.370289+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_criteria": "acceptance/programme/S02.toml is green against the published snapshot at the recorded SHA, with the S2 gate proven: two tenants isolated including RLS, and login works. The long-job lease/recovery proof under two workers was issue #2's P2; it is proved by `apps/server/tests/jobs_lease_two_workers.rs` at d367a4a9, and issue #2 closes with the lane PR.",
        "assignment": "Rework the delivered S02 skeleton by the reconstituted MSP/TOGAF lifecycle (U5a, issue #526, tranche 1), recording the A\u2013D artefacts, the delivery contract and the Phase-G compliance review, and closing the project once the long-job proof issue #2 named is landed in this batch.",
        "responsibilities": {
          "approver": "conveyor-approver",
          "architecture board": "conveyor-architecture-board",
          "programme architect": "conveyor-e2e"
        },
        "retrospective": true,
        "scope": "The ten-member workspace and one `conveyor` binary delivered by S02: eleven platform tables in `migrations/0001_platform.sql`, forced RLS on the nine tenant-owned tables, OIDC and development authentication, the fail-closed `app_licence` gate, the fenced job runner, the replaying `/api/events` stream, and the declared `shell/login` surface for S12."
      },
      "created_at": "2026-11-21T19:10:20.569282+00:00",
      "id": "01a1ff84-4425-75d9-8772-08e09cf71069",
      "kind": "statement_of_architecture_work",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d27-7b45-abb5-bf851a4c3d4a",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Statement of Architecture Work \u2014 S02 Skeleton (retrospective, 2026-11-21)",
      "updated_at": "2026-11-21T19:10:30.370289+00:00",
      "version": 2
    },
    {
      "approval_id": "01a1ff89-1794-79d0-8707-f7614987ee7c",
      "approved_at": "2026-11-21T19:15:42.114015+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_criteria": "The SPEC_V2 \u00a712 T1 gate: one project with a baseline, a change request and a refused self-approval; WSJF recomputes from inputs; the portfolio view lists the in-flight set; a dependency cycle is refused; a benefit profile without baseline, target, method or owner is refused; a benefit-map edge names its five levels. The ten issue-#72 scenarios are proved by the named real-Postgres tests in crates/actions/tests/plan_spine.rs and crates/api/tests/approval_dual.rs; the rework's acceptance instrument is acceptance/programme/T1.toml. The A\u2013D set is approved, the delivery contract is live and board-approved, the Phase-G review cites the standing delegation, and the closure gate is decided by an approver other than its requester.",
        "assignment": "Rework the V2 slice T1 (SPEC_V2 \u00a712, issue #72) by the reconstituted TOGAF/MSP lifecycle: produce and publish the seven mandatory Phase A\u2013D artefacts, the charter and the delivery contract, take the project baseline with the one WBS deliverable, record the Phase-G compliance review, publish the project's expected outputs (`project-brief`, `evidence`) and the closure review, and re-close through the one gate.",
        "responsibilities": {
          "approver": "conveyor-approver",
          "architecture board": "conveyor-architecture-board",
          "programme architect": "conveyor-e2e"
        },
        "retrospective": true,
        "scope": "the plan spine and programme-definition rows of SPEC_V2 \u00a712: wbs_node, project_baseline, project_register_item, project_dependency, programme_cadence, programme_tranche, benefit_profile, benefit_link, benefit_transition, stakeholder_profile, programme_baseline, and the widened governed_asset kinds; the spine action families; and the requester/executor exclusion in approvals.decide. Out of scope: the decision ladder (T2), the PM job (T3), cadence materialisation and PI planning and the benefits-realization procedure (T10), metrics (T11), and any migration of V1's outline tree."
      },
      "created_at": "2026-11-21T19:15:31.506201+00:00",
      "id": "01a1ff89-02bd-7b6d-902e-ffa5902cc7f5",
      "kind": "statement_of_architecture_work",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d32-7c81-8365-371217d16ef7",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Statement of Architecture Work \u2014 T1 Plan spine (retrospective, U5a)",
      "updated_at": "2026-11-21T19:15:42.114015+00:00",
      "version": 2
    },
    {
      "approval_id": "01a1ff8d-b4cd-74f9-9f32-2b9f6cae33cd",
      "approved_at": "2026-11-21T19:20:43.741951+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_criteria": "acceptance/programme/T11.toml is green against the published snapshot at the re-close: every metric and every metering level recomputes from rows; the reconciliation with billing_service is exact at six decimals or opens an incident; a C0\u2013C5 level moves only when the measured evidence crosses its recorded threshold, naming that threshold version; a gate that never refused is flagged. The A\u2013D set is approved, the delivery contract is live and board-approved, the Phase-G review cites the published standing delegation, and the closure gate is decided by an approver other than its requester.",
        "assignment": "Rework the V2 slice T11 (SPEC_V2 \u00a77.5, \u00a710.4, \u00a712; issues #84 and #458) by the reconstituted TOGAF/MSP lifecycle: produce and approve the Phase A\u2013D mandatory artefacts, this Statement of Architecture Work, the delivery contract, the Phase-G compliance review and the closure review; publish the declared outputs; and re-close the project through the one gate.",
        "responsibilities": {
          "approver": "conveyor-approver",
          "architecture board": "conveyor-architecture-board",
          "programme architect": "conveyor-e2e"
        },
        "retrospective": true,
        "scope": "The metrics, metering and maturity capability delivered by #84 (commit 183f5111, 2026-11-19) and the live Metering screen delivered by #458 (commit 0a8a6e95, 2026-11-20): migration 0059_metrics.sql, crates/domain/src/metrics.rs, crates/store/src/metrics.rs, crates/actions/src/metrics/mod.rs, the eight metrics actions, the billing.summary reconciliation input, the incident card type, the served-spec lock and the console screen. Charging, eval/benchmark-ledger quality metrics, knowledge metrics without ledgers and per-tool health are out of scope."
      },
      "created_at": "2026-11-21T19:20:34.079029+00:00",
      "id": "01a1ff8d-a0ad-7a91-b026-d9a2575daa3f",
      "kind": "statement_of_architecture_work",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d36-782b-8b18-ff07a64dedbe",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Statement of Architecture Work \u2014 T11 Metrics, metering and maturity (retrospective, 2026-11-21)",
      "updated_at": "2026-11-21T19:20:43.741951+00:00",
      "version": 2
    },
    {
      "approval_id": "01a2005a-8c6e-708a-84df-ab16d175072e",
      "approved_at": "2026-11-21T23:04:28.797665+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_criteria": "The SPEC_V2 \u00a712 T2 gate: one audit shape across a rule, a laya and a human decision; a tenant refinement changes a threshold without a code change; every decision pins the refinement and laya-config versions it read; and a generated draft cannot transition a card. The first three are proved by named tests in `crates/actions/tests/decision_ladder.rs`; the fourth is proved on the `ladder.apply_draft` and `documents.update` paths only, and is refuted on the `documents.compose` create path by v1-t2-1. The rework's acceptance instrument is `acceptance/programme/T2.toml`. The A\u2013D set and this contract are board-approved, and the Phase-G review cites the standing delegation and records the compliance level non_conformant.",
        "assignment": "Rework the V2 slice T2 (SPEC_V2 \u00a77 and \u00a712, issue #73) by the reconstituted TOGAF/MSP lifecycle: produce and publish the seven mandatory Phase A\u2013D artefacts, the charter, this Statement of Architecture Work and the delivery contract, record the project's one WBS deliverable, take the Phase-G compliance review against the \u00a712 gate, and publish the project's expected outputs (`project-brief`, `evidence`). The project remains ACTIVE in this pass: v1-t2-1 (a generated draft can be attached by `documents.compose` with no gate) blocks the fourth gate clause, so no closure is attempted.",
        "responsibilities": {
          "approver": "conveyor-approver",
          "architecture board": "conveyor-architecture-board",
          "programme architect": "conveyor-e2e"
        },
        "retrospective": true,
        "scope": "the decision ladder and generation split of SPEC_V2 \u00a77: the `decision` write shape and its three rungs; `decision_option`, `decision_policy`, `decision_policy_refinement` and `laya_inference_config`; the `ladder.*`, `decision_policies.*`, `refinements.*` and `laya_configs.*` actions; the human gate and the `draft.apply` gate; and the real-Postgres acceptance suites `decision_ladder.rs` and `ladder_human_gate.rs`. Out of scope: the PM job (T3), the tool platform (T13), metrics and metering (T11), T10 cadence work, the S15 judge's laya call, and the ADR board's `decisions.*` family."
      },
      "created_at": "2026-11-21T23:04:18.681795+00:00",
      "id": "01a2005a-7886-7f2d-9b49-53d174544ee9",
      "kind": "statement_of_architecture_work",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d33-7282-b7b0-6dde32c38ab1",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Statement of Architecture Work \u2014 T2 Decision ladder (retrospective, U5a)",
      "updated_at": "2026-11-21T23:04:28.797665+00:00",
      "version": 2
    },
    {
      "approval_id": "01a20061-d19f-7269-9f5c-113f3aeb0001",
      "approved_at": "2026-11-21T23:12:26.539242+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_criteria": "The SPEC \u00a78 S3 gate: proptest on transitions and schema review. Property (a) \u2014 no transition leaves list.kind and archived_at contradictory, proved by board.rs::archived_implies_the_card_sits_in_an_archive_list and ::restore_off_a_non_archive_list_is_an_error. Property (b) \u2014 claim not granted twice without release or expiry, proved as tested by claim_race.rs::thirty_two_racers_get_exactly_one_grant_and_the_fence_is_monotonic, with the lease-exclusivity half recorded as the P1 package v1-s03-1. Property (c) \u2014 one pending approval per (run, gate), proved by approval_race.rs::sixteen_racers_create_exactly_one_pending_approval. Property (d) \u2014 terminal run and dense revision, proved by transitions.rs::a_terminal_run_rejects_every_transition_and_a_revision_is_dense. Tenant isolation is proved by rls_domain.rs::the_fourteen_domain_tables_isolate_runtime_owner_and_superuser. The schema review against data-arch \u00a72.3/\u00a72.4 admits the P2 package v1-s03-2. The rework's acceptance instrument is acceptance/programme/S03.toml; the closure gate is decided by an approver other than its requester.",
        "assignment": "Rework the V1 slice S03 (SPEC \u00a76, \u00a78 S3) by the reconstituted TOGAF/MSP lifecycle: produce and publish the seven mandatory Phase A\u2013D artefacts, the charter and the delivery contract, take the project baseline with the one WBS deliverable, record the Phase-G compliance review, publish the project's expected outputs (`project-brief`, `evidence`) and the closure review, and re-close through the one gate on the P0-only gate.",
        "responsibilities": {
          "approver": "conveyor-approver",
          "architecture board": "conveyor-architecture-board",
          "programme architect": "conveyor-e2e"
        },
        "retrospective": true,
        "scope": "the baseline domain of SPEC \u00a75.3 and \u00a76: the fourteen tables of migrations/0002_domain.sql (programme, project, board, list, card_type, card, run, approval, approval_decision, governed_asset, trace_link, catalogue_entry, revision, andon_state), the may_move matrix and the run/approval/asset state machines, the store `_tx` modules with TenantId, and the catalogue_entry.kind vocabulary. Out of scope: every route and action (S04\u2013S06), the board satellites (S05), channels and delivery (S06), outlines, quality and project_request (S07), models, views and portfolio registers (S08), documents and secrets (S09), conversations (S10), procedures (S11), workflow (S13) and the capability columns (S15)."
      },
      "created_at": "2026-11-21T23:12:15.079018+00:00",
      "id": "01a20061-bd73-7a89-b08c-bd8b867eb061",
      "kind": "statement_of_architecture_work",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d28-743b-86c7-0d0698ed69c1",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Statement of Architecture Work \u2014 S03 Domain and schema (retrospective, 2026-11-21)",
      "updated_at": "2026-11-21T23:12:26.539242+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Acceptance criteria

The conditions the architecture must meet to close Phase A.

```json
{
  "category": "statement-of-architecture-work",
  "count": 1,
  "rows": [
    {
      "approval_id": "01a2293f-3bdd-7a56-907f-1945ad07614f",
      "approved_at": "2026-11-29T21:39:01.294809+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_criteria": "The gate is the plan's \u00a77 twelve-step sequence: ten tables row-level-security forced and migration 0026 present in `_sqlx_migrations`; a second pending sign-off refused by `uq_appr_eval_pending`; no run without both sign-offs, with the refusal naming the missing gate and an edit voiding a decided sign-off whose artifact digest no longer matches; the subject input type carrying no `expected` bytes; the held-out wall enforced by access rather than by a prompt; a failed attempt unable to occupy its `(case, rep)` slot; cost derived with a negative column count asserting no eval table has a cost column; the oracle \u2248100% and null \u22480% controls plus the judge's three known negatives; the variant grammar, the grade-object shape and the label length enforced as database invariants; no answer-key or sign-off action machine-reachable; the served surface matching `served-spec.lock.json`; and the whole suite under fmt and clippy. `acceptance/programme/S19.toml` is the manifest that carries this gate.",
        "assignment": "The architecture work assigns S19 the eval instrument as a product surface: ten eval tables, a frozen `eval_version` under one digest, cases with a write-only `expected`, metrics with a declared grader kind, two literal sign-off pauses, a per-case driver that invokes through the action engine, four graders, a recomputable report and a construction audit. The work replaces the skill's file layout \u2014 `results.jsonl`, `traces/` and `report.html` under `.claude/hillclimb/<flow>/` \u2014 with rows: the rows are the record, the files are the export. The statement is retrospective, describing the assignment the plan set and the state the 2026-11-28 snapshot carries.",
        "contract": "The contract commits to one invocation path \u2014 the runner calls a registered action through S04's engine and never builds a model request of its own \u2014 and to one model call, S10's `completions.create` against `inference-router`. Sign-offs are S06 `approval` rows with a nullable `eval_id` and their own partial unique index, an additive ALTER on S03's table recorded as a contract change, so a sign-off is answerable in the web, Telegram and MCP channels with no second escalation primitive. Cost is derived from `inference_call`, never stored (D23): `inference_call.caller_kind` gains `eval` and the table gains a nullable `eval_run_id` that references S19's run and never a `benchmark_run` id. The answer key is structurally unreachable \u2014 no view, export or agent tool carries `expected`, and `evals:approve` is absent from `AGENT_TOOLS` along with `eval_signoffs.*` and `eval_runs.start`.",
        "responsibilities": "The programme architect authors this retrospective set under the standing delegation; the Architecture Board reviews the Phase A\u2013D artefacts and the SoAW; the SRO is accountable for the capability and the tranche outcome; the eval author, a tenant member holding `evals:write`, builds and edits the instrument; an owner or admin holding `evals:approve` signs the inputs, the grading, the cost and the harness, and starts a full run; S12 owns the six screens the plan declares. The author of the pack is not the accepting role, so the separation of duties holds.",
        "retrospective": "This statement is authored on 2026-11-28 for the tranche-8 rework. No contemporaneous statement of architecture work exists: the delivery was recorded in the slice plan and its issues, and the project row stays active. The statement therefore records the terms the plan set, the decisions \u00a79 closes and the open questions \u00a710 leaves, and it names what the snapshot does and does not prove rather than implying a ceremonial review that never happened.",
        "scope": "In scope are the ten tables, the `approval.eval_id` column and its partial unique index, the thirty-three actions, the `evals:read`, `evals:write` and `evals:approve` scopes, the seven events, the four jobs (`eval.case.run`, `eval.run.tick`, `eval.reap`, `eval.prune`), the three built-in versioned prompts, and screens 15\u201320 declared so S12 cannot invent them. Out of scope are any UI built here, any model call of S19's own \u2014 the runner invokes a registered action and never reconstructs a request \u2014 model or embedding hosting, the hillclimb loop and cost search (S20), the benchmark instrument (S17/S18), absorbing `inference-router` or `billing_service`, and grading paths rather than outcomes for agentic subjects."
      },
      "created_at": "2026-11-29T21:38:57.873921+00:00",
      "id": "01a2293f-34dd-775d-9da4-522966296836",
      "kind": "statement_of_architecture_work",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Statement of Architecture Work \u2014 S19 Eval Builder (retrospective, 2026-11-28)",
      "updated_at": "2026-11-29T21:39:01.294809+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

```json
{
  "category": "statement-of-architecture-work",
  "count": 43,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-11-19T07:50:28.603416+00:00",
      "approved_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "body": {
        "acceptance_criteria": [
          "D1 \u2014 the artefact standard and repository: a catalog's entries are rows, an approved artefact is immutable and a supersede writes version 2, and a reuse link is searchable across plateaus.",
          "D2 \u2014 the Preliminary capability: the tailored profile names each phase's mandatory set by plateau, the board is a governance body row, and a maturity assessment carries all nine dimensions and a skills assessment all seven categories.",
          "D3 \u2014 the architecture project and phase gates: an approved artefact set and a live contract advance a phase, a draft artefact refuses the advance naming the artefact, and a contract change re-opens the gate.",
          "D4 \u2014 delivery compliance: a design gate without a live contract refuses, a superseded contract refuses naming its status, and one compliance level per review and a dated waiver without an owner are refused.",
          "D5 \u2014 change management: a review's exactly-one outcome is a change row or a kata candidate, and a review with no verdict cannot close the phase.",
          "D6 \u2014 the console surface: the Architecture destination renders its tabs from the live aggregates and each interaction records state."
        ],
        "assignment": "Deliver the TOGAF ADM capability as rows and actions in the one workspace: the artefact standard and repository, the Preliminary capability, the architecture project and its phase gates, delivery compliance, change management, and its console surface.",
        "responsibilities": "The programme architect (the maintainer sessions under the owner's authority) delivers and evidences each deliverable; the Architecture Board reviews and approves; the programme owner accepts the capability.",
        "scope": "The eleven tables of migration 0054 and the 26 architecture.* actions that expose them; the four ADM contract kinds; the seeded ten-type artefact standard; the Architecture Board; the maturity and skills baselines; and the Architecture capability screen (D6). The design is docs/plans/T9-architecture-capability.md."
      },
      "created_at": "2026-11-19T07:42:46.140382+00:00",
      "id": "01a1f2c2-0e1a-787f-9011-46b424d1ec71",
      "kind": "statement_of_architecture_work",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d35-7bd1-945d-cea12c5dfd6d",
      "requested_by": null,
      "status": "superseded",
      "superseded_by_id": "01a2023e-4e59-75ad-b2ab-fd7d014511d2",
      "supersedes_id": null,
      "title": "Statement of Architecture Work \u2014 the TOGAF ADM capability (T9)",
      "updated_at": "2026-11-22T07:52:45.884024+00:00",
      "version": 3
    },
    {
      "approval_id": "01a1fdd2-74eb-7fe3-a424-cdf02d021931",
      "approved_at": "2026-11-21T11:16:38.828544+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_criteria": "acceptance/programme/P0.toml is green against the live record at the published SHA",
        "assignment": "Rework the programme definition project P0 by the reconstituted MSP/TOGAF lifecycle (U5a, issue #526).",
        "delegation_ref": "01a1fb9f-ac2d-732d-b274-1079be3dd2b3",
        "manifest": "acceptance/programme/P0.toml",
        "responsibilities": {
          "approver": "conveyor-approver",
          "architecture board": "conveyor-architecture-board",
          "programme architect": "conveyor-e2e"
        },
        "retrospective": true,
        "scope": "the 21 programme-definition outputs, the charter and scope baseline, the benefit and governance baselines, the tranche-0 record and the closure review"
      },
      "created_at": "2026-11-21T11:16:21.046667+00:00",
      "id": "01a1fdd2-5041-7f80-8032-3305751d498c",
      "kind": "statement_of_architecture_work",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Statement of Architecture Work \u2014 P0 programme definition (retrospective, U5a)",
      "updated_at": "2026-11-21T11:16:38.828544+00:00",
      "version": 2
    },
    {
      "approval_id": "01a1ff2f-c76b-7bfe-b71a-a39294a95644",
      "approved_at": "2026-11-21T17:38:09.721121+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_criteria": "acceptance/programme/S01.toml is green against the live record at the published SHA; the decision record marks the unmeasured values not recoverable.",
        "assignment": "Rework the UI-stack spike by the reconstituted lifecycle (U5a, #526); the decision itself was made 2026-11-08.",
        "manifest": "acceptance/programme/S01.toml",
        "responsibilities": {
          "approver": "conveyor-approver",
          "architecture board": "conveyor-architecture-board",
          "programme architect": "conveyor-e2e"
        },
        "retrospective": true,
        "scope": "ADR 0001 and its measured table: interaction TTI, bundle, first render, drag frames, SSE\u2192DOM, memory, cold build and auth."
      },
      "created_at": "2026-11-21T17:36:38.122067+00:00",
      "id": "01a1ff2e-7974-74cd-be6d-377e3c0071a4",
      "kind": "statement_of_architecture_work",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d27-724c-9bae-af96b2d926b1",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Statement of Architecture Work \u2014 S01 (retrospective, 2026-11-21)",
      "updated_at": "2026-11-21T17:38:09.721121+00:00",
      "version": 2
    },
    {
      "approval_id": "01a1ff37-f693-7336-8c6d-fe98f6f5c7b7",
      "approved_at": "2026-11-21T17:47:05.975622+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_criteria": "acceptance/programme/S00.toml is green against the live record at the published SHA; the inventory's 244 dropped rows are the gate's evidence.",
        "assignment": "Rework the usage inventory project by the reconstituted lifecycle (U5a, #526); the inventory itself was delivered 2026-11-07/08.",
        "manifest": "acceptance/programme/S00.toml",
        "responsibilities": {
          "approver": "conveyor-approver",
          "architecture board": "conveyor-architecture-board",
          "programme architect": "conveyor-e2e"
        },
        "retrospective": true,
        "scope": "The 1,300-row parity inventory: 218 used, 295 rare, 543 unused, 244 dropped, across fr (798), RM (314), Planka (96) and n8n (92)."
      },
      "created_at": "2026-11-21T17:46:54.771712+00:00",
      "id": "01a1ff37-e240-779b-aab5-74a3fa86ecad",
      "kind": "statement_of_architecture_work",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Statement of Architecture Work \u2014 S00 (retrospective, 2026-11-21)",
      "updated_at": "2026-11-21T17:47:05.975622+00:00",
      "version": 2
    },
    {
      "approval_id": "01a1ff3c-8f0f-7326-b8a7-2de4d2eb6597",
      "approved_at": "2026-11-21T17:52:06.626934+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_criteria": "Four, each with its check: (1) the public site renders the programme from Postgres \u2014 `data/snapshot.js` carries the programme's rows and the public sidebar names it only when the snapshot does (#470, 7d4e0d27); (2) a published output appears at its stable URL \u2014 165 committed output pages, every one named by `docs/design/docs/outputs.js` (#516, 06ba0fe3); (3) signed out there is no API request and no write control \u2014 `node docs/design/scripts/check-console.cjs`; (4) the pack's claims are checked like code \u2014 `build-coverage.py --check`, `build-docs.py --check` and the surface checks in the `design-pack` job of `.github/workflows/ci-public.yml`. The project's own gate is `acceptance/programme/DESIGN-PUBLISH.toml`.",
        "assignment": "Deliver to the programme owner, the Architecture Board and every outside reader the published studio design pack that makes the SPEC_V2 operating model readable and challengeable from a browser, and keep it live from the application image. This is the Phase A architecture work of a programme-level project in tranche 0, held to `docs/design/STUDIO-SPEC.md`. Recorded retrospectively on 2026-11-21: the pack was built and published by units #32, #33, #36, #37, #89, #97, #103 and #149, all closed.",
        "manifest": "acceptance/programme/DESIGN-PUBLISH.toml",
        "responsibilities": {
          "approver": "conveyor-approver",
          "architecture board": "conveyor-architecture-board",
          "programme architect": "conveyor-e2e"
        },
        "retrospective": true,
        "scope": "The Phase A artefact set at plateau psa \u2014 stakeholder map (matrix), driver/goal/objective catalog, requirements catalog and solution concept (diagram) \u2014 with the Phase B\u2013D catalogues: business capability map, data entity catalog and technology standards. The published surfaces: `studio.html` offline, `https://conveyor.nonagentic.ai/design/` from the app image, `/design/data/snapshot.js` read from the tenant's rows, and `/design/docs/output-<id>.html` for every published output. Out of scope: any V2 backend aggregate, any signed-out write path, and the retired homepage mirror."
      },
      "created_at": "2026-11-21T17:51:55.933191+00:00",
      "id": "01a1ff3c-7aad-7dda-820e-1c7d85fe70a8",
      "kind": "statement_of_architecture_work",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d39-7414-b43c-450de170ffe1",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Statement of Architecture Work \u2014 DESIGN-PUBLISH: the published studio design pack",
      "updated_at": "2026-11-21T17:52:06.626934+00:00",
      "version": 2
    },
    {
      "approval_id": "01a1ff41-2c98-7646-b835-7c7a96e1ca6e",
      "approved_at": "2026-11-21T17:57:08.762631+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_criteria": "The manifest `acceptance/programme/SPEC-V2.toml` is green: the closure review exists, every declared closure output (`evidence`, `closure-review`) is published, and the project re-closes through the one gate decided by an approver other than its requester. The Phase-G compliance review records exactly one standard level against this contract and cites the published standing delegation. The seven A\u2013D artefacts are approved rows with their entries; no outcome-level claim substitutes for them.",
        "assignment": "Produce and publish SPEC V2 as the programme's adopted operating model, and prove it through the programme's executable acceptance. The work is the document and its decision set \u2014 `docs/SPEC_V2.md`, decisions D28\u2013D63 \u2014 with the ownership, organisational, work, decision, tool and rigour models it defines. This Statement of Architecture Work is recorded retrospectively on 2026-11-21 for the tranche-0 rework (issue #526) under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; the project's real, contemporaneous statement was never recorded and is not recoverable.",
        "manifest": "acceptance/programme/SPEC-V2.toml",
        "responsibilities": {
          "approver": "conveyor-approver",
          "architecture board": "conveyor-architecture-board",
          "programme architect": "conveyor-e2e"
        },
        "retrospective": true,
        "scope": "The V2 document and its decisions, and the phase A\u2013D architecture artefacts this contract governs: the stakeholder map, the driver/goal/objective catalog, the requirements catalog and the solution concept (phase A); the business capability map (phase B); the data entity/data component catalog (phase C); the technology standards catalog (phase D). Not in scope: V1's S-slices (not re-opened), the V2 delivery slices T0\u2013T17 (their own projects), and `docs/SPEC_LEGACY_KAG.md` (D54)."
      },
      "created_at": "2026-11-21T17:56:58.859998+00:00",
      "id": "01a1ff41-19f9-77bb-aa4a-f416f0d758e3",
      "kind": "statement_of_architecture_work",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d39-7f3b-bd04-211f7dfe1e50",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Statement of Architecture Work \u2014 SPEC-V2, the organisational operating model (retrospective, 2026-11-21)",
      "updated_at": "2026-11-21T17:57:08.762631+00:00",
      "version": 2
    },
    {
      "approval_id": "01a1ff45-c6f7-7a7d-ab9f-0c9c8293147e",
      "approved_at": "2026-11-21T18:02:10.160888+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_criteria": "acceptance/programme/T0.toml is green against the live record at the published SHA: a job is created, a release is published, a binding pins its hash, a run on a retired binding refuses 409 job_binding_stale, no concept has two stores, and a test-only third executor kind registers without editing the run path. The A\u2013D set is approved, the delivery contract is live and board-approved, the Phase-G review cites the published standing delegation, and the closure gate is decided by an approver other than its requester.",
        "assignment": "Rework the V2 slice T0 (SPEC_V2 \u00a712, issue #34) by the reconstituted TOGAF/MSP lifecycle: produce and publish the Phase A\u2013D mandatory artefacts, the charter and the delivery contract, the Phase-G compliance review and the closure review, declare the closure outputs and re-close through the one gate.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/T0.toml",
        "responsibilities": {
          "approver": "conveyor-approver",
          "architecture board": "conveyor-architecture-board",
          "programme architect": "conveyor-e2e"
        },
        "retrospective": true,
        "scope": "the model and its invariants (SPEC_V2 \u00a73 P1\u2013P11, \u00a74.1\u2013\u00a74.6, \u00a710.1, \u00a710.3): the organisation spine \u2014 industry, ordered departments, job_catalogue, the immutable job_release and the tenant-scoped job_binding; the decision-ladder types; and the internal Executor contract. The action contracts are those the registry serves and served-spec.lock.json pins. Execution behaviour is T2; the plan spine is T1; the tool platform is T13."
      },
      "created_at": "2026-11-21T18:02:00.126911+00:00",
      "id": "01a1ff45-b2ce-7276-8a88-cf3d744e7976",
      "kind": "statement_of_architecture_work",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d32-7734-98da-fb7f1e2386c7",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Statement of Architecture Work \u2014 T0 Model and contracts (retrospective, U5a)",
      "updated_at": "2026-11-21T18:02:10.160888+00:00",
      "version": 2
    },
    {
      "approval_id": "01a1ff84-57c3-7f67-9229-94bf0188732d",
      "approved_at": "2026-11-21T19:10:30.370289+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_criteria": "acceptance/programme/S02.toml is green against the published snapshot at the recorded SHA, with the S2 gate proven: two tenants isolated including RLS, and login works. The long-job lease/recovery proof under two workers was issue #2's P2; it is proved by `apps/server/tests/jobs_lease_two_workers.rs` at d367a4a9, and issue #2 closes with the lane PR.",
        "assignment": "Rework the delivered S02 skeleton by the reconstituted MSP/TOGAF lifecycle (U5a, issue #526, tranche 1), recording the A\u2013D artefacts, the delivery contract and the Phase-G compliance review, and closing the project once the long-job proof issue #2 named is landed in this batch.",
        "responsibilities": {
          "approver": "conveyor-approver",
          "architecture board": "conveyor-architecture-board",
          "programme architect": "conveyor-e2e"
        },
        "retrospective": true,
        "scope": "The ten-member workspace and one `conveyor` binary delivered by S02: eleven platform tables in `migrations/0001_platform.sql`, forced RLS on the nine tenant-owned tables, OIDC and development authentication, the fail-closed `app_licence` gate, the fenced job runner, the replaying `/api/events` stream, and the declared `shell/login` surface for S12."
      },
      "created_at": "2026-11-21T19:10:20.569282+00:00",
      "id": "01a1ff84-4425-75d9-8772-08e09cf71069",
      "kind": "statement_of_architecture_work",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d27-7b45-abb5-bf851a4c3d4a",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Statement of Architecture Work \u2014 S02 Skeleton (retrospective, 2026-11-21)",
      "updated_at": "2026-11-21T19:10:30.370289+00:00",
      "version": 2
    },
    {
      "approval_id": "01a1ff89-1794-79d0-8707-f7614987ee7c",
      "approved_at": "2026-11-21T19:15:42.114015+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_criteria": "The SPEC_V2 \u00a712 T1 gate: one project with a baseline, a change request and a refused self-approval; WSJF recomputes from inputs; the portfolio view lists the in-flight set; a dependency cycle is refused; a benefit profile without baseline, target, method or owner is refused; a benefit-map edge names its five levels. The ten issue-#72 scenarios are proved by the named real-Postgres tests in crates/actions/tests/plan_spine.rs and crates/api/tests/approval_dual.rs; the rework's acceptance instrument is acceptance/programme/T1.toml. The A\u2013D set is approved, the delivery contract is live and board-approved, the Phase-G review cites the standing delegation, and the closure gate is decided by an approver other than its requester.",
        "assignment": "Rework the V2 slice T1 (SPEC_V2 \u00a712, issue #72) by the reconstituted TOGAF/MSP lifecycle: produce and publish the seven mandatory Phase A\u2013D artefacts, the charter and the delivery contract, take the project baseline with the one WBS deliverable, record the Phase-G compliance review, publish the project's expected outputs (`project-brief`, `evidence`) and the closure review, and re-close through the one gate.",
        "responsibilities": {
          "approver": "conveyor-approver",
          "architecture board": "conveyor-architecture-board",
          "programme architect": "conveyor-e2e"
        },
        "retrospective": true,
        "scope": "the plan spine and programme-definition rows of SPEC_V2 \u00a712: wbs_node, project_baseline, project_register_item, project_dependency, programme_cadence, programme_tranche, benefit_profile, benefit_link, benefit_transition, stakeholder_profile, programme_baseline, and the widened governed_asset kinds; the spine action families; and the requester/executor exclusion in approvals.decide. Out of scope: the decision ladder (T2), the PM job (T3), cadence materialisation and PI planning and the benefits-realization procedure (T10), metrics (T11), and any migration of V1's outline tree."
      },
      "created_at": "2026-11-21T19:15:31.506201+00:00",
      "id": "01a1ff89-02bd-7b6d-902e-ffa5902cc7f5",
      "kind": "statement_of_architecture_work",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d32-7c81-8365-371217d16ef7",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Statement of Architecture Work \u2014 T1 Plan spine (retrospective, U5a)",
      "updated_at": "2026-11-21T19:15:42.114015+00:00",
      "version": 2
    },
    {
      "approval_id": "01a1ff8d-b4cd-74f9-9f32-2b9f6cae33cd",
      "approved_at": "2026-11-21T19:20:43.741951+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_criteria": "acceptance/programme/T11.toml is green against the published snapshot at the re-close: every metric and every metering level recomputes from rows; the reconciliation with billing_service is exact at six decimals or opens an incident; a C0\u2013C5 level moves only when the measured evidence crosses its recorded threshold, naming that threshold version; a gate that never refused is flagged. The A\u2013D set is approved, the delivery contract is live and board-approved, the Phase-G review cites the published standing delegation, and the closure gate is decided by an approver other than its requester.",
        "assignment": "Rework the V2 slice T11 (SPEC_V2 \u00a77.5, \u00a710.4, \u00a712; issues #84 and #458) by the reconstituted TOGAF/MSP lifecycle: produce and approve the Phase A\u2013D mandatory artefacts, this Statement of Architecture Work, the delivery contract, the Phase-G compliance review and the closure review; publish the declared outputs; and re-close the project through the one gate.",
        "responsibilities": {
          "approver": "conveyor-approver",
          "architecture board": "conveyor-architecture-board",
          "programme architect": "conveyor-e2e"
        },
        "retrospective": true,
        "scope": "The metrics, metering and maturity capability delivered by #84 (commit 183f5111, 2026-11-19) and the live Metering screen delivered by #458 (commit 0a8a6e95, 2026-11-20): migration 0059_metrics.sql, crates/domain/src/metrics.rs, crates/store/src/metrics.rs, crates/actions/src/metrics/mod.rs, the eight metrics actions, the billing.summary reconciliation input, the incident card type, the served-spec lock and the console screen. Charging, eval/benchmark-ledger quality metrics, knowledge metrics without ledgers and per-tool health are out of scope."
      },
      "created_at": "2026-11-21T19:20:34.079029+00:00",
      "id": "01a1ff8d-a0ad-7a91-b026-d9a2575daa3f",
      "kind": "statement_of_architecture_work",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d36-782b-8b18-ff07a64dedbe",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Statement of Architecture Work \u2014 T11 Metrics, metering and maturity (retrospective, 2026-11-21)",
      "updated_at": "2026-11-21T19:20:43.741951+00:00",
      "version": 2
    },
    {
      "approval_id": "01a2005a-8c6e-708a-84df-ab16d175072e",
      "approved_at": "2026-11-21T23:04:28.797665+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_criteria": "The SPEC_V2 \u00a712 T2 gate: one audit shape across a rule, a laya and a human decision; a tenant refinement changes a threshold without a code change; every decision pins the refinement and laya-config versions it read; and a generated draft cannot transition a card. The first three are proved by named tests in `crates/actions/tests/decision_ladder.rs`; the fourth is proved on the `ladder.apply_draft` and `documents.update` paths only, and is refuted on the `documents.compose` create path by v1-t2-1. The rework's acceptance instrument is `acceptance/programme/T2.toml`. The A\u2013D set and this contract are board-approved, and the Phase-G review cites the standing delegation and records the compliance level non_conformant.",
        "assignment": "Rework the V2 slice T2 (SPEC_V2 \u00a77 and \u00a712, issue #73) by the reconstituted TOGAF/MSP lifecycle: produce and publish the seven mandatory Phase A\u2013D artefacts, the charter, this Statement of Architecture Work and the delivery contract, record the project's one WBS deliverable, take the Phase-G compliance review against the \u00a712 gate, and publish the project's expected outputs (`project-brief`, `evidence`). The project remains ACTIVE in this pass: v1-t2-1 (a generated draft can be attached by `documents.compose` with no gate) blocks the fourth gate clause, so no closure is attempted.",
        "responsibilities": {
          "approver": "conveyor-approver",
          "architecture board": "conveyor-architecture-board",
          "programme architect": "conveyor-e2e"
        },
        "retrospective": true,
        "scope": "the decision ladder and generation split of SPEC_V2 \u00a77: the `decision` write shape and its three rungs; `decision_option`, `decision_policy`, `decision_policy_refinement` and `laya_inference_config`; the `ladder.*`, `decision_policies.*`, `refinements.*` and `laya_configs.*` actions; the human gate and the `draft.apply` gate; and the real-Postgres acceptance suites `decision_ladder.rs` and `ladder_human_gate.rs`. Out of scope: the PM job (T3), the tool platform (T13), metrics and metering (T11), T10 cadence work, the S15 judge's laya call, and the ADR board's `decisions.*` family."
      },
      "created_at": "2026-11-21T23:04:18.681795+00:00",
      "id": "01a2005a-7886-7f2d-9b49-53d174544ee9",
      "kind": "statement_of_architecture_work",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d33-7282-b7b0-6dde32c38ab1",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Statement of Architecture Work \u2014 T2 Decision ladder (retrospective, U5a)",
      "updated_at": "2026-11-21T23:04:28.797665+00:00",
      "version": 2
    },
    {
      "approval_id": "01a20061-d19f-7269-9f5c-113f3aeb0001",
      "approved_at": "2026-11-21T23:12:26.539242+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_criteria": "The SPEC \u00a78 S3 gate: proptest on transitions and schema review. Property (a) \u2014 no transition leaves list.kind and archived_at contradictory, proved by board.rs::archived_implies_the_card_sits_in_an_archive_list and ::restore_off_a_non_archive_list_is_an_error. Property (b) \u2014 claim not granted twice without release or expiry, proved as tested by claim_race.rs::thirty_two_racers_get_exactly_one_grant_and_the_fence_is_monotonic, with the lease-exclusivity half recorded as the P1 package v1-s03-1. Property (c) \u2014 one pending approval per (run, gate), proved by approval_race.rs::sixteen_racers_create_exactly_one_pending_approval. Property (d) \u2014 terminal run and dense revision, proved by transitions.rs::a_terminal_run_rejects_every_transition_and_a_revision_is_dense. Tenant isolation is proved by rls_domain.rs::the_fourteen_domain_tables_isolate_runtime_owner_and_superuser. The schema review against data-arch \u00a72.3/\u00a72.4 admits the P2 package v1-s03-2. The rework's acceptance instrument is acceptance/programme/S03.toml; the closure gate is decided by an approver other than its requester.",
        "assignment": "Rework the V1 slice S03 (SPEC \u00a76, \u00a78 S3) by the reconstituted TOGAF/MSP lifecycle: produce and publish the seven mandatory Phase A\u2013D artefacts, the charter and the delivery contract, take the project baseline with the one WBS deliverable, record the Phase-G compliance review, publish the project's expected outputs (`project-brief`, `evidence`) and the closure review, and re-close through the one gate on the P0-only gate.",
        "responsibilities": {
          "approver": "conveyor-approver",
          "architecture board": "conveyor-architecture-board",
          "programme architect": "conveyor-e2e"
        },
        "retrospective": true,
        "scope": "the baseline domain of SPEC \u00a75.3 and \u00a76: the fourteen tables of migrations/0002_domain.sql (programme, project, board, list, card_type, card, run, approval, approval_decision, governed_asset, trace_link, catalogue_entry, revision, andon_state), the may_move matrix and the run/approval/asset state machines, the store `_tx` modules with TenantId, and the catalogue_entry.kind vocabulary. Out of scope: every route and action (S04\u2013S06), the board satellites (S05), channels and delivery (S06), outlines, quality and project_request (S07), models, views and portfolio registers (S08), documents and secrets (S09), conversations (S10), procedures (S11), workflow (S13) and the capability columns (S15)."
      },
      "created_at": "2026-11-21T23:12:15.079018+00:00",
      "id": "01a20061-bd73-7a89-b08c-bd8b867eb061",
      "kind": "statement_of_architecture_work",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d28-743b-86c7-0d0698ed69c1",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Statement of Architecture Work \u2014 S03 Domain and schema (retrospective, 2026-11-21)",
      "updated_at": "2026-11-21T23:12:26.539242+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Contract

The contract record, its version and its approval.

```json
{
  "category": "statement-of-architecture-work",
  "count": 1,
  "rows": [
    {
      "approval_id": "01a2293f-3bdd-7a56-907f-1945ad07614f",
      "approved_at": "2026-11-29T21:39:01.294809+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_criteria": "The gate is the plan's \u00a77 twelve-step sequence: ten tables row-level-security forced and migration 0026 present in `_sqlx_migrations`; a second pending sign-off refused by `uq_appr_eval_pending`; no run without both sign-offs, with the refusal naming the missing gate and an edit voiding a decided sign-off whose artifact digest no longer matches; the subject input type carrying no `expected` bytes; the held-out wall enforced by access rather than by a prompt; a failed attempt unable to occupy its `(case, rep)` slot; cost derived with a negative column count asserting no eval table has a cost column; the oracle \u2248100% and null \u22480% controls plus the judge's three known negatives; the variant grammar, the grade-object shape and the label length enforced as database invariants; no answer-key or sign-off action machine-reachable; the served surface matching `served-spec.lock.json`; and the whole suite under fmt and clippy. `acceptance/programme/S19.toml` is the manifest that carries this gate.",
        "assignment": "The architecture work assigns S19 the eval instrument as a product surface: ten eval tables, a frozen `eval_version` under one digest, cases with a write-only `expected`, metrics with a declared grader kind, two literal sign-off pauses, a per-case driver that invokes through the action engine, four graders, a recomputable report and a construction audit. The work replaces the skill's file layout \u2014 `results.jsonl`, `traces/` and `report.html` under `.claude/hillclimb/<flow>/` \u2014 with rows: the rows are the record, the files are the export. The statement is retrospective, describing the assignment the plan set and the state the 2026-11-28 snapshot carries.",
        "contract": "The contract commits to one invocation path \u2014 the runner calls a registered action through S04's engine and never builds a model request of its own \u2014 and to one model call, S10's `completions.create` against `inference-router`. Sign-offs are S06 `approval` rows with a nullable `eval_id` and their own partial unique index, an additive ALTER on S03's table recorded as a contract change, so a sign-off is answerable in the web, Telegram and MCP channels with no second escalation primitive. Cost is derived from `inference_call`, never stored (D23): `inference_call.caller_kind` gains `eval` and the table gains a nullable `eval_run_id` that references S19's run and never a `benchmark_run` id. The answer key is structurally unreachable \u2014 no view, export or agent tool carries `expected`, and `evals:approve` is absent from `AGENT_TOOLS` along with `eval_signoffs.*` and `eval_runs.start`.",
        "responsibilities": "The programme architect authors this retrospective set under the standing delegation; the Architecture Board reviews the Phase A\u2013D artefacts and the SoAW; the SRO is accountable for the capability and the tranche outcome; the eval author, a tenant member holding `evals:write`, builds and edits the instrument; an owner or admin holding `evals:approve` signs the inputs, the grading, the cost and the harness, and starts a full run; S12 owns the six screens the plan declares. The author of the pack is not the accepting role, so the separation of duties holds.",
        "retrospective": "This statement is authored on 2026-11-28 for the tranche-8 rework. No contemporaneous statement of architecture work exists: the delivery was recorded in the slice plan and its issues, and the project row stays active. The statement therefore records the terms the plan set, the decisions \u00a79 closes and the open questions \u00a710 leaves, and it names what the snapshot does and does not prove rather than implying a ceremonial review that never happened.",
        "scope": "In scope are the ten tables, the `approval.eval_id` column and its partial unique index, the thirty-three actions, the `evals:read`, `evals:write` and `evals:approve` scopes, the seven events, the four jobs (`eval.case.run`, `eval.run.tick`, `eval.reap`, `eval.prune`), the three built-in versioned prompts, and screens 15\u201320 declared so S12 cannot invent them. Out of scope are any UI built here, any model call of S19's own \u2014 the runner invokes a registered action and never reconstructs a request \u2014 model or embedding hosting, the hillclimb loop and cost search (S20), the benchmark instrument (S17/S18), absorbing `inference-router` or `billing_service`, and grading paths rather than outcomes for agentic subjects."
      },
      "created_at": "2026-11-29T21:38:57.873921+00:00",
      "id": "01a2293f-34dd-775d-9da4-522966296836",
      "kind": "statement_of_architecture_work",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Statement of Architecture Work \u2014 S19 Eval Builder (retrospective, 2026-11-28)",
      "updated_at": "2026-11-29T21:39:01.294809+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

```json
{
  "category": "statement-of-architecture-work",
  "count": 43,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-11-19T07:50:28.603416+00:00",
      "approved_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "body": {
        "acceptance_criteria": [
          "D1 \u2014 the artefact standard and repository: a catalog's entries are rows, an approved artefact is immutable and a supersede writes version 2, and a reuse link is searchable across plateaus.",
          "D2 \u2014 the Preliminary capability: the tailored profile names each phase's mandatory set by plateau, the board is a governance body row, and a maturity assessment carries all nine dimensions and a skills assessment all seven categories.",
          "D3 \u2014 the architecture project and phase gates: an approved artefact set and a live contract advance a phase, a draft artefact refuses the advance naming the artefact, and a contract change re-opens the gate.",
          "D4 \u2014 delivery compliance: a design gate without a live contract refuses, a superseded contract refuses naming its status, and one compliance level per review and a dated waiver without an owner are refused.",
          "D5 \u2014 change management: a review's exactly-one outcome is a change row or a kata candidate, and a review with no verdict cannot close the phase.",
          "D6 \u2014 the console surface: the Architecture destination renders its tabs from the live aggregates and each interaction records state."
        ],
        "assignment": "Deliver the TOGAF ADM capability as rows and actions in the one workspace: the artefact standard and repository, the Preliminary capability, the architecture project and its phase gates, delivery compliance, change management, and its console surface.",
        "responsibilities": "The programme architect (the maintainer sessions under the owner's authority) delivers and evidences each deliverable; the Architecture Board reviews and approves; the programme owner accepts the capability.",
        "scope": "The eleven tables of migration 0054 and the 26 architecture.* actions that expose them; the four ADM contract kinds; the seeded ten-type artefact standard; the Architecture Board; the maturity and skills baselines; and the Architecture capability screen (D6). The design is docs/plans/T9-architecture-capability.md."
      },
      "created_at": "2026-11-19T07:42:46.140382+00:00",
      "id": "01a1f2c2-0e1a-787f-9011-46b424d1ec71",
      "kind": "statement_of_architecture_work",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d35-7bd1-945d-cea12c5dfd6d",
      "requested_by": null,
      "status": "superseded",
      "superseded_by_id": "01a2023e-4e59-75ad-b2ab-fd7d014511d2",
      "supersedes_id": null,
      "title": "Statement of Architecture Work \u2014 the TOGAF ADM capability (T9)",
      "updated_at": "2026-11-22T07:52:45.884024+00:00",
      "version": 3
    },
    {
      "approval_id": "01a1fdd2-74eb-7fe3-a424-cdf02d021931",
      "approved_at": "2026-11-21T11:16:38.828544+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_criteria": "acceptance/programme/P0.toml is green against the live record at the published SHA",
        "assignment": "Rework the programme definition project P0 by the reconstituted MSP/TOGAF lifecycle (U5a, issue #526).",
        "delegation_ref": "01a1fb9f-ac2d-732d-b274-1079be3dd2b3",
        "manifest": "acceptance/programme/P0.toml",
        "responsibilities": {
          "approver": "conveyor-approver",
          "architecture board": "conveyor-architecture-board",
          "programme architect": "conveyor-e2e"
        },
        "retrospective": true,
        "scope": "the 21 programme-definition outputs, the charter and scope baseline, the benefit and governance baselines, the tranche-0 record and the closure review"
      },
      "created_at": "2026-11-21T11:16:21.046667+00:00",
      "id": "01a1fdd2-5041-7f80-8032-3305751d498c",
      "kind": "statement_of_architecture_work",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Statement of Architecture Work \u2014 P0 programme definition (retrospective, U5a)",
      "updated_at": "2026-11-21T11:16:38.828544+00:00",
      "version": 2
    },
    {
      "approval_id": "01a1ff2f-c76b-7bfe-b71a-a39294a95644",
      "approved_at": "2026-11-21T17:38:09.721121+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_criteria": "acceptance/programme/S01.toml is green against the live record at the published SHA; the decision record marks the unmeasured values not recoverable.",
        "assignment": "Rework the UI-stack spike by the reconstituted lifecycle (U5a, #526); the decision itself was made 2026-11-08.",
        "manifest": "acceptance/programme/S01.toml",
        "responsibilities": {
          "approver": "conveyor-approver",
          "architecture board": "conveyor-architecture-board",
          "programme architect": "conveyor-e2e"
        },
        "retrospective": true,
        "scope": "ADR 0001 and its measured table: interaction TTI, bundle, first render, drag frames, SSE\u2192DOM, memory, cold build and auth."
      },
      "created_at": "2026-11-21T17:36:38.122067+00:00",
      "id": "01a1ff2e-7974-74cd-be6d-377e3c0071a4",
      "kind": "statement_of_architecture_work",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d27-724c-9bae-af96b2d926b1",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Statement of Architecture Work \u2014 S01 (retrospective, 2026-11-21)",
      "updated_at": "2026-11-21T17:38:09.721121+00:00",
      "version": 2
    },
    {
      "approval_id": "01a1ff37-f693-7336-8c6d-fe98f6f5c7b7",
      "approved_at": "2026-11-21T17:47:05.975622+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_criteria": "acceptance/programme/S00.toml is green against the live record at the published SHA; the inventory's 244 dropped rows are the gate's evidence.",
        "assignment": "Rework the usage inventory project by the reconstituted lifecycle (U5a, #526); the inventory itself was delivered 2026-11-07/08.",
        "manifest": "acceptance/programme/S00.toml",
        "responsibilities": {
          "approver": "conveyor-approver",
          "architecture board": "conveyor-architecture-board",
          "programme architect": "conveyor-e2e"
        },
        "retrospective": true,
        "scope": "The 1,300-row parity inventory: 218 used, 295 rare, 543 unused, 244 dropped, across fr (798), RM (314), Planka (96) and n8n (92)."
      },
      "created_at": "2026-11-21T17:46:54.771712+00:00",
      "id": "01a1ff37-e240-779b-aab5-74a3fa86ecad",
      "kind": "statement_of_architecture_work",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Statement of Architecture Work \u2014 S00 (retrospective, 2026-11-21)",
      "updated_at": "2026-11-21T17:47:05.975622+00:00",
      "version": 2
    },
    {
      "approval_id": "01a1ff3c-8f0f-7326-b8a7-2de4d2eb6597",
      "approved_at": "2026-11-21T17:52:06.626934+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_criteria": "Four, each with its check: (1) the public site renders the programme from Postgres \u2014 `data/snapshot.js` carries the programme's rows and the public sidebar names it only when the snapshot does (#470, 7d4e0d27); (2) a published output appears at its stable URL \u2014 165 committed output pages, every one named by `docs/design/docs/outputs.js` (#516, 06ba0fe3); (3) signed out there is no API request and no write control \u2014 `node docs/design/scripts/check-console.cjs`; (4) the pack's claims are checked like code \u2014 `build-coverage.py --check`, `build-docs.py --check` and the surface checks in the `design-pack` job of `.github/workflows/ci-public.yml`. The project's own gate is `acceptance/programme/DESIGN-PUBLISH.toml`.",
        "assignment": "Deliver to the programme owner, the Architecture Board and every outside reader the published studio design pack that makes the SPEC_V2 operating model readable and challengeable from a browser, and keep it live from the application image. This is the Phase A architecture work of a programme-level project in tranche 0, held to `docs/design/STUDIO-SPEC.md`. Recorded retrospectively on 2026-11-21: the pack was built and published by units #32, #33, #36, #37, #89, #97, #103 and #149, all closed.",
        "manifest": "acceptance/programme/DESIGN-PUBLISH.toml",
        "responsibilities": {
          "approver": "conveyor-approver",
          "architecture board": "conveyor-architecture-board",
          "programme architect": "conveyor-e2e"
        },
        "retrospective": true,
        "scope": "The Phase A artefact set at plateau psa \u2014 stakeholder map (matrix), driver/goal/objective catalog, requirements catalog and solution concept (diagram) \u2014 with the Phase B\u2013D catalogues: business capability map, data entity catalog and technology standards. The published surfaces: `studio.html` offline, `https://conveyor.nonagentic.ai/design/` from the app image, `/design/data/snapshot.js` read from the tenant's rows, and `/design/docs/output-<id>.html` for every published output. Out of scope: any V2 backend aggregate, any signed-out write path, and the retired homepage mirror."
      },
      "created_at": "2026-11-21T17:51:55.933191+00:00",
      "id": "01a1ff3c-7aad-7dda-820e-1c7d85fe70a8",
      "kind": "statement_of_architecture_work",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d39-7414-b43c-450de170ffe1",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Statement of Architecture Work \u2014 DESIGN-PUBLISH: the published studio design pack",
      "updated_at": "2026-11-21T17:52:06.626934+00:00",
      "version": 2
    },
    {
      "approval_id": "01a1ff41-2c98-7646-b835-7c7a96e1ca6e",
      "approved_at": "2026-11-21T17:57:08.762631+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_criteria": "The manifest `acceptance/programme/SPEC-V2.toml` is green: the closure review exists, every declared closure output (`evidence`, `closure-review`) is published, and the project re-closes through the one gate decided by an approver other than its requester. The Phase-G compliance review records exactly one standard level against this contract and cites the published standing delegation. The seven A\u2013D artefacts are approved rows with their entries; no outcome-level claim substitutes for them.",
        "assignment": "Produce and publish SPEC V2 as the programme's adopted operating model, and prove it through the programme's executable acceptance. The work is the document and its decision set \u2014 `docs/SPEC_V2.md`, decisions D28\u2013D63 \u2014 with the ownership, organisational, work, decision, tool and rigour models it defines. This Statement of Architecture Work is recorded retrospectively on 2026-11-21 for the tranche-0 rework (issue #526) under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; the project's real, contemporaneous statement was never recorded and is not recoverable.",
        "manifest": "acceptance/programme/SPEC-V2.toml",
        "responsibilities": {
          "approver": "conveyor-approver",
          "architecture board": "conveyor-architecture-board",
          "programme architect": "conveyor-e2e"
        },
        "retrospective": true,
        "scope": "The V2 document and its decisions, and the phase A\u2013D architecture artefacts this contract governs: the stakeholder map, the driver/goal/objective catalog, the requirements catalog and the solution concept (phase A); the business capability map (phase B); the data entity/data component catalog (phase C); the technology standards catalog (phase D). Not in scope: V1's S-slices (not re-opened), the V2 delivery slices T0\u2013T17 (their own projects), and `docs/SPEC_LEGACY_KAG.md` (D54)."
      },
      "created_at": "2026-11-21T17:56:58.859998+00:00",
      "id": "01a1ff41-19f9-77bb-aa4a-f416f0d758e3",
      "kind": "statement_of_architecture_work",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d39-7f3b-bd04-211f7dfe1e50",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Statement of Architecture Work \u2014 SPEC-V2, the organisational operating model (retrospective, 2026-11-21)",
      "updated_at": "2026-11-21T17:57:08.762631+00:00",
      "version": 2
    },
    {
      "approval_id": "01a1ff45-c6f7-7a7d-ab9f-0c9c8293147e",
      "approved_at": "2026-11-21T18:02:10.160888+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_criteria": "acceptance/programme/T0.toml is green against the live record at the published SHA: a job is created, a release is published, a binding pins its hash, a run on a retired binding refuses 409 job_binding_stale, no concept has two stores, and a test-only third executor kind registers without editing the run path. The A\u2013D set is approved, the delivery contract is live and board-approved, the Phase-G review cites the published standing delegation, and the closure gate is decided by an approver other than its requester.",
        "assignment": "Rework the V2 slice T0 (SPEC_V2 \u00a712, issue #34) by the reconstituted TOGAF/MSP lifecycle: produce and publish the Phase A\u2013D mandatory artefacts, the charter and the delivery contract, the Phase-G compliance review and the closure review, declare the closure outputs and re-close through the one gate.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/T0.toml",
        "responsibilities": {
          "approver": "conveyor-approver",
          "architecture board": "conveyor-architecture-board",
          "programme architect": "conveyor-e2e"
        },
        "retrospective": true,
        "scope": "the model and its invariants (SPEC_V2 \u00a73 P1\u2013P11, \u00a74.1\u2013\u00a74.6, \u00a710.1, \u00a710.3): the organisation spine \u2014 industry, ordered departments, job_catalogue, the immutable job_release and the tenant-scoped job_binding; the decision-ladder types; and the internal Executor contract. The action contracts are those the registry serves and served-spec.lock.json pins. Execution behaviour is T2; the plan spine is T1; the tool platform is T13."
      },
      "created_at": "2026-11-21T18:02:00.126911+00:00",
      "id": "01a1ff45-b2ce-7276-8a88-cf3d744e7976",
      "kind": "statement_of_architecture_work",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d32-7734-98da-fb7f1e2386c7",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Statement of Architecture Work \u2014 T0 Model and contracts (retrospective, U5a)",
      "updated_at": "2026-11-21T18:02:10.160888+00:00",
      "version": 2
    },
    {
      "approval_id": "01a1ff84-57c3-7f67-9229-94bf0188732d",
      "approved_at": "2026-11-21T19:10:30.370289+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_criteria": "acceptance/programme/S02.toml is green against the published snapshot at the recorded SHA, with the S2 gate proven: two tenants isolated including RLS, and login works. The long-job lease/recovery proof under two workers was issue #2's P2; it is proved by `apps/server/tests/jobs_lease_two_workers.rs` at d367a4a9, and issue #2 closes with the lane PR.",
        "assignment": "Rework the delivered S02 skeleton by the reconstituted MSP/TOGAF lifecycle (U5a, issue #526, tranche 1), recording the A\u2013D artefacts, the delivery contract and the Phase-G compliance review, and closing the project once the long-job proof issue #2 named is landed in this batch.",
        "responsibilities": {
          "approver": "conveyor-approver",
          "architecture board": "conveyor-architecture-board",
          "programme architect": "conveyor-e2e"
        },
        "retrospective": true,
        "scope": "The ten-member workspace and one `conveyor` binary delivered by S02: eleven platform tables in `migrations/0001_platform.sql`, forced RLS on the nine tenant-owned tables, OIDC and development authentication, the fail-closed `app_licence` gate, the fenced job runner, the replaying `/api/events` stream, and the declared `shell/login` surface for S12."
      },
      "created_at": "2026-11-21T19:10:20.569282+00:00",
      "id": "01a1ff84-4425-75d9-8772-08e09cf71069",
      "kind": "statement_of_architecture_work",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d27-7b45-abb5-bf851a4c3d4a",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Statement of Architecture Work \u2014 S02 Skeleton (retrospective, 2026-11-21)",
      "updated_at": "2026-11-21T19:10:30.370289+00:00",
      "version": 2
    },
    {
      "approval_id": "01a1ff89-1794-79d0-8707-f7614987ee7c",
      "approved_at": "2026-11-21T19:15:42.114015+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_criteria": "The SPEC_V2 \u00a712 T1 gate: one project with a baseline, a change request and a refused self-approval; WSJF recomputes from inputs; the portfolio view lists the in-flight set; a dependency cycle is refused; a benefit profile without baseline, target, method or owner is refused; a benefit-map edge names its five levels. The ten issue-#72 scenarios are proved by the named real-Postgres tests in crates/actions/tests/plan_spine.rs and crates/api/tests/approval_dual.rs; the rework's acceptance instrument is acceptance/programme/T1.toml. The A\u2013D set is approved, the delivery contract is live and board-approved, the Phase-G review cites the standing delegation, and the closure gate is decided by an approver other than its requester.",
        "assignment": "Rework the V2 slice T1 (SPEC_V2 \u00a712, issue #72) by the reconstituted TOGAF/MSP lifecycle: produce and publish the seven mandatory Phase A\u2013D artefacts, the charter and the delivery contract, take the project baseline with the one WBS deliverable, record the Phase-G compliance review, publish the project's expected outputs (`project-brief`, `evidence`) and the closure review, and re-close through the one gate.",
        "responsibilities": {
          "approver": "conveyor-approver",
          "architecture board": "conveyor-architecture-board",
          "programme architect": "conveyor-e2e"
        },
        "retrospective": true,
        "scope": "the plan spine and programme-definition rows of SPEC_V2 \u00a712: wbs_node, project_baseline, project_register_item, project_dependency, programme_cadence, programme_tranche, benefit_profile, benefit_link, benefit_transition, stakeholder_profile, programme_baseline, and the widened governed_asset kinds; the spine action families; and the requester/executor exclusion in approvals.decide. Out of scope: the decision ladder (T2), the PM job (T3), cadence materialisation and PI planning and the benefits-realization procedure (T10), metrics (T11), and any migration of V1's outline tree."
      },
      "created_at": "2026-11-21T19:15:31.506201+00:00",
      "id": "01a1ff89-02bd-7b6d-902e-ffa5902cc7f5",
      "kind": "statement_of_architecture_work",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d32-7c81-8365-371217d16ef7",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Statement of Architecture Work \u2014 T1 Plan spine (retrospective, U5a)",
      "updated_at": "2026-11-21T19:15:42.114015+00:00",
      "version": 2
    },
    {
      "approval_id": "01a1ff8d-b4cd-74f9-9f32-2b9f6cae33cd",
      "approved_at": "2026-11-21T19:20:43.741951+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_criteria": "acceptance/programme/T11.toml is green against the published snapshot at the re-close: every metric and every metering level recomputes from rows; the reconciliation with billing_service is exact at six decimals or opens an incident; a C0\u2013C5 level moves only when the measured evidence crosses its recorded threshold, naming that threshold version; a gate that never refused is flagged. The A\u2013D set is approved, the delivery contract is live and board-approved, the Phase-G review cites the published standing delegation, and the closure gate is decided by an approver other than its requester.",
        "assignment": "Rework the V2 slice T11 (SPEC_V2 \u00a77.5, \u00a710.4, \u00a712; issues #84 and #458) by the reconstituted TOGAF/MSP lifecycle: produce and approve the Phase A\u2013D mandatory artefacts, this Statement of Architecture Work, the delivery contract, the Phase-G compliance review and the closure review; publish the declared outputs; and re-close the project through the one gate.",
        "responsibilities": {
          "approver": "conveyor-approver",
          "architecture board": "conveyor-architecture-board",
          "programme architect": "conveyor-e2e"
        },
        "retrospective": true,
        "scope": "The metrics, metering and maturity capability delivered by #84 (commit 183f5111, 2026-11-19) and the live Metering screen delivered by #458 (commit 0a8a6e95, 2026-11-20): migration 0059_metrics.sql, crates/domain/src/metrics.rs, crates/store/src/metrics.rs, crates/actions/src/metrics/mod.rs, the eight metrics actions, the billing.summary reconciliation input, the incident card type, the served-spec lock and the console screen. Charging, eval/benchmark-ledger quality metrics, knowledge metrics without ledgers and per-tool health are out of scope."
      },
      "created_at": "2026-11-21T19:20:34.079029+00:00",
      "id": "01a1ff8d-a0ad-7a91-b026-d9a2575daa3f",
      "kind": "statement_of_architecture_work",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d36-782b-8b18-ff07a64dedbe",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Statement of Architecture Work \u2014 T11 Metrics, metering and maturity (retrospective, 2026-11-21)",
      "updated_at": "2026-11-21T19:20:43.741951+00:00",
      "version": 2
    },
    {
      "approval_id": "01a2005a-8c6e-708a-84df-ab16d175072e",
      "approved_at": "2026-11-21T23:04:28.797665+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_criteria": "The SPEC_V2 \u00a712 T2 gate: one audit shape across a rule, a laya and a human decision; a tenant refinement changes a threshold without a code change; every decision pins the refinement and laya-config versions it read; and a generated draft cannot transition a card. The first three are proved by named tests in `crates/actions/tests/decision_ladder.rs`; the fourth is proved on the `ladder.apply_draft` and `documents.update` paths only, and is refuted on the `documents.compose` create path by v1-t2-1. The rework's acceptance instrument is `acceptance/programme/T2.toml`. The A\u2013D set and this contract are board-approved, and the Phase-G review cites the standing delegation and records the compliance level non_conformant.",
        "assignment": "Rework the V2 slice T2 (SPEC_V2 \u00a77 and \u00a712, issue #73) by the reconstituted TOGAF/MSP lifecycle: produce and publish the seven mandatory Phase A\u2013D artefacts, the charter, this Statement of Architecture Work and the delivery contract, record the project's one WBS deliverable, take the Phase-G compliance review against the \u00a712 gate, and publish the project's expected outputs (`project-brief`, `evidence`). The project remains ACTIVE in this pass: v1-t2-1 (a generated draft can be attached by `documents.compose` with no gate) blocks the fourth gate clause, so no closure is attempted.",
        "responsibilities": {
          "approver": "conveyor-approver",
          "architecture board": "conveyor-architecture-board",
          "programme architect": "conveyor-e2e"
        },
        "retrospective": true,
        "scope": "the decision ladder and generation split of SPEC_V2 \u00a77: the `decision` write shape and its three rungs; `decision_option`, `decision_policy`, `decision_policy_refinement` and `laya_inference_config`; the `ladder.*`, `decision_policies.*`, `refinements.*` and `laya_configs.*` actions; the human gate and the `draft.apply` gate; and the real-Postgres acceptance suites `decision_ladder.rs` and `ladder_human_gate.rs`. Out of scope: the PM job (T3), the tool platform (T13), metrics and metering (T11), T10 cadence work, the S15 judge's laya call, and the ADR board's `decisions.*` family."
      },
      "created_at": "2026-11-21T23:04:18.681795+00:00",
      "id": "01a2005a-7886-7f2d-9b49-53d174544ee9",
      "kind": "statement_of_architecture_work",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d33-7282-b7b0-6dde32c38ab1",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Statement of Architecture Work \u2014 T2 Decision ladder (retrospective, U5a)",
      "updated_at": "2026-11-21T23:04:28.797665+00:00",
      "version": 2
    },
    {
      "approval_id": "01a20061-d19f-7269-9f5c-113f3aeb0001",
      "approved_at": "2026-11-21T23:12:26.539242+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_criteria": "The SPEC \u00a78 S3 gate: proptest on transitions and schema review. Property (a) \u2014 no transition leaves list.kind and archived_at contradictory, proved by board.rs::archived_implies_the_card_sits_in_an_archive_list and ::restore_off_a_non_archive_list_is_an_error. Property (b) \u2014 claim not granted twice without release or expiry, proved as tested by claim_race.rs::thirty_two_racers_get_exactly_one_grant_and_the_fence_is_monotonic, with the lease-exclusivity half recorded as the P1 package v1-s03-1. Property (c) \u2014 one pending approval per (run, gate), proved by approval_race.rs::sixteen_racers_create_exactly_one_pending_approval. Property (d) \u2014 terminal run and dense revision, proved by transitions.rs::a_terminal_run_rejects_every_transition_and_a_revision_is_dense. Tenant isolation is proved by rls_domain.rs::the_fourteen_domain_tables_isolate_runtime_owner_and_superuser. The schema review against data-arch \u00a72.3/\u00a72.4 admits the P2 package v1-s03-2. The rework's acceptance instrument is acceptance/programme/S03.toml; the closure gate is decided by an approver other than its requester.",
        "assignment": "Rework the V1 slice S03 (SPEC \u00a76, \u00a78 S3) by the reconstituted TOGAF/MSP lifecycle: produce and publish the seven mandatory Phase A\u2013D artefacts, the charter and the delivery contract, take the project baseline with the one WBS deliverable, record the Phase-G compliance review, publish the project's expected outputs (`project-brief`, `evidence`) and the closure review, and re-close through the one gate on the P0-only gate.",
        "responsibilities": {
          "approver": "conveyor-approver",
          "architecture board": "conveyor-architecture-board",
          "programme architect": "conveyor-e2e"
        },
        "retrospective": true,
        "scope": "the baseline domain of SPEC \u00a75.3 and \u00a76: the fourteen tables of migrations/0002_domain.sql (programme, project, board, list, card_type, card, run, approval, approval_decision, governed_asset, trace_link, catalogue_entry, revision, andon_state), the may_move matrix and the run/approval/asset state machines, the store `_tx` modules with TenantId, and the catalogue_entry.kind vocabulary. Out of scope: every route and action (S04\u2013S06), the board satellites (S05), channels and delivery (S06), outlines, quality and project_request (S07), models, views and portfolio registers (S08), documents and secrets (S09), conversations (S10), procedures (S11), workflow (S13) and the capability columns (S15)."
      },
      "created_at": "2026-11-21T23:12:15.079018+00:00",
      "id": "01a20061-bd73-7a89-b08c-bd8b867eb061",
      "kind": "statement_of_architecture_work",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d28-743b-86c7-0d0698ed69c1",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Statement of Architecture Work \u2014 S03 Domain and schema (retrospective, 2026-11-21)",
      "updated_at": "2026-11-21T23:12:26.539242+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```
