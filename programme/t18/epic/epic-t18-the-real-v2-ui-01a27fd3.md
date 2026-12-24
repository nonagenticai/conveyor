---
document_id: "01a27fd3-ea47-702b-a669-4e90a0d4cece"
version: 1
title: "Epic — T18 The real V2 UI"
project: "T18"
unit: "T18"
category: "epic"
published_at: "2026-12-16T17:09:45.863929+00:00"
---

# Epic

T18 — The real V2 UI: make every V2 destination a real route in the conveyor application
(`apps/web`), with its screen module, read/write contract, honest states and Playwright spec, so
that a signed-in tenant drives the programme from the application rather than from the static
design pack.

## Epic

After T18 a signed-in tenant drives, from the conveyor's own application:

- portfolio → programme → project → work package (with the work package's §5.8 story, scenarios,
  INVEST and DoD);
- organisation → release → binding;
- procedures intake → publish;
- tools call → ledger;
- improve → kata → adoption;
- operations incident → postmortem;
- the ADM phase rail.

The outcome is measured from the app's real route table and specs, not from the mock (D64, D65):
`scripts/build-v2-coverage.py --check` reads `docs/SPEC_V2.md` §10.5, `apps/web/src/app.rs` and
`apps/web/e2e/*.spec.ts`. The current record carries 13 destination rows `exists` from a real route
and a present spec, and 74 `exists` / 5 `extend` rows in total. The design pack stays the public
programme site at `/design/` and the reviewed reference; no production screen renders a fixture.

The live project is `T18` `01a20c80-b734-748a-b299-879ea19be681` in programme `conveyor buildout`
`01a1d039-0d24-7d16-ae52-4841e96ccfac` (portfolio `01a2377d-6a8b-7035-a6e1-2ffd1524c337`,
tranche 4, track `v2`, ADM phase `G`). It is `active` at version 12 after the 2026-12-16 reopen on
the measured capability gaps; the live delivery contract is `01a27f93-6aed-7d44-975a-0c39194a0909`
(board decision `01a27f93-a9c4-7d3c-b1f8-a63be96bf575`), the Phase-G review is
`01a27f94-10ba-7d42-bf81-074009ae5d16` (consistent, citing published delegation
`01a2757e-5905-778d-bf46-25155d50a106`), the baseline is
`01a22405-2922-7b24-8caf-9a825acc6f07`, and the acceptance manifest is
`acceptance/programme/T18.toml`.

## Features

| Feature | Route and spec | Owning slices | Acceptance |
|---|---|---|---|
| Organisation | `/organisation` — `organisation.spec.ts` | T0, T2 | departments/jobs, job catalogue and release, bindings, authority matrix, approval policies, decision refinements, laya config, job performance and metering; route and spec present in the coverage record |
| Procedures | `/procedures` — `procedures.spec.ts` | T16 | capability → procedure → step, SOP/RDF/OWL and BPMN/Visio/draw.io intake, PDDL step workspace, knowledge-pack pairing, process map, publish |
| Authoring | `/authoring` — `authoring.spec.ts` | T17 | intake queue (chat and documents), asset draft catalogue, review/publish, asset dependency status |
| Portfolio | `/portfolio`, `/portfolio/:programme_id` — `portfolio.spec.ts` | T1, T10 | tenant portfolios with programmes and solo projects, in-flight set, shared config and dependency graph, WSJF backlog, cadence, capacity, per-project metering, L1/L2 delivery view |
| Meetings | `/meetings`, `/meetings/:id` — `meetings.spec.ts` | T19 | invitations and seats, meeting room with agenda/pre-reads/evidence and recorded positions, asynchronous decision queue, minutes and action items, forum history |
| Programme | `/programme` — `programme.spec.ts` | T10 | mandate, brief, blueprint and business case, benefit profiles and benefits map, project dossier, tranches and end-of-tranche reviews, stakeholder profiles, transition and realised benefits |
| Architecture | `/design/adm` — `adm.spec.ts` | T9 | Preliminary capability, ADM phases A–H with artefact sets and contracts, artefact repository, compliance reviews and waivers, SoAW and RfAW |
| Documents | `/documents` — `documents.spec.ts` | S09 | filterable list, compose and upload, detail with Markdown body, revision history and publish window |
| Plan | `/plan` — `plan.spec.ts` | T1 | WBS, baseline vs forecast, registers, change control, work-package §5.8 spec, Boards join to the project's GitHub issues |
| Improve | `/improve` — `improve.spec.ts` | T4, T5 | coach triage, kata queue and six Gets, lessons, adoption |
| Operations | `/operations` — `operations.spec.ts` | T7 | incidents, on-call, runbooks, dry-run and gated writes, postmortems, andon |
| Tools | `/tools` — `tools.spec.ts` | T13–T15 | toolkit versions, bindings and grants, effect ceilings, call ledger, probes, BYO, authoring, MinIO adapter, credential profiles |
| Content studio | `/studio` — `studio.spec.ts` | T15 | content tool bench: speech, transcription, browser recording, deck rendering and media executor monitor |

The five delivery units under issue #559 are merged: #562 T18-1 (shell, route registry and the
delivery view; PR #603), #563 T18-2 (Organisation, Jobs, Agents, Decisions, Project types, Plan
and Validation; PR #618), #564 T18-3 (Procedures, Capabilities, Authoring, Execution and run
history; PR #631), #565 T18-4 (Tools, Metering, Operations and Improve; PR #702), #566 T18-5
(Architecture capability, System architecture, Knowledge and the T12 acceptance; PR #818). Issue
#848 (every V2 destination's spec asserts empty, error, happy and one refusal) is closed. The
acceptance commands are `python3 scripts/build-v2-coverage.py --check` (T18-coverage),
`python3 scripts/ci/tests/t18_capability.py` (T18-capability), and the destination specs under
`web.yml`; `acceptance/programme/T18.toml` carries the 16 gate checks.

## Enablers

- One Leptos CSR/WASM application in `apps/web`, one `Router`, one sidebar and one top bar in
  `apps/web/src/app.rs`; the nav groups are trimmed to destinations that exist and gated by
  `has_action`. T18 adds no table, action, event or port; it exposes the action families of
  SPEC_V2 §10.4.
- The Playwright harness (`apps/web/e2e/fixture.ts`, `dev-server.mjs`, `playwright.config.ts`)
  and the `web.yml` workflow that runs the destination specs.
- The V2 coverage instrument `scripts/build-v2-coverage.py` and its record
  `docs/evidence/v2-coverage.json`, which reports `exists` only from a real non-Gate route and a
  present spec that references the route.
- The executable capability check `scripts/ci/tests/t18_capability.py` (added under #2898) that
  measures the four-state convention, the fixture rule and the seven app-driven chains offline.
- The project acceptance manifest `acceptance/programme/T18.toml` and the verifier
  `scripts/verify-project.py`.
- The live governance set: project brief, architecture artefacts A–D, Statement of Architecture
  Work `01a23d07-1bb2-75b7-80d2-baa21214b0b0`, Statement of Intent
  `01a23f96-1f16-7c21-a69c-1d6228f57280`, live delivery contract
  `01a27f93-6aed-7d44-975a-0c39194a0909`, Phase-G review
  `01a27f94-10ba-7d42-bf81-074009ae5d16`, WBS deliverable
  `01a22405-291a-72f4-9829-d62d4702c217`, baseline `01a22405-2922-7b24-8caf-9a825acc6f07`,
  registers, change control, user stories, acceptance criteria, DoR, DoD, project dossier and the
  waiver position.
- The design pack kept as the public programme site at `/design/` and the reviewed reference
  (`docs/design/v2.js`, D64/D65); a pack page is never cited as implementation evidence.

## WSJF

| Field | Value |
|---|---|
| WBS deliverable | `01a22405-291a-72f4-9829-d62d4702c217` — "T18 The real V2 UI — the route-and-spec delivery of every V2 destination" (accepted 2026-11-28) |
| Business value | 9 |
| Time criticality | 7 |
| Risk reduction / opportunity enablement | 10 |
| Job size | 5 |
| Cost of delay | 9 + 7 + 10 = 26 |
| WSJF | 26 / 5 = 5.2 |

The same inputs are recorded for T18 in the tranche-4 backlog-refinement cadence
`01a202a2-2705-7392-a2d1-03ca2b3a174e`. Against the ten rows scored there, T18's 5.2 places third
after S05 and S09 (both 5.6), ahead of T10 and T9 (4.12), T14 (3.62), S07 (3.5), T16 (3.12), T19
(2.15) and T4 (2.08).

## Dependencies

- Needs (from `meta.depends_on`): T0, T1, T2, T3, P0 — the model and contracts, the plan spine,
  the decision ladder, the PM job and the programme definition.
- Acceptance-blocked-by the owning slices: T4, T5, T7, T9, T10, T11, T13, T16 and T17, because
  each destination's live scenarios wait on its owning slice; T18 closes after T12, whose
  organisation loop is driven from the UI. While a slice is absent the destination renders **not
  yet live**, names the missing action or slice, and keeps its route honest.
- Related: #784 (`conveyor-buildout — the SPEC_V2 programme`), #559 (T18 normative spec, plan and
  programme artefacts), #526 (its generated record is rebased and regenerated, never hand-merged).

## PI objectives

The tranche-4 PI objectives `01a27588-0364-7368-a1e5-b38a79d10423` (cadence
`01a202a1-dbb9-7e49-b64a-cf97c3fab095`) and PI plan `01a27588-05e8-7673-9257-68e9c6ab63dc` carry
the increment this epic contributes to:

- **O1 (BV 10, committed)** — the tranche-4 record sets are evidenced and their manifests green;
  T18's record set is `acceptance/programme/T18.toml` and its `verify-project.py --project T18`
  gate (with T9 and T10 first).
- **O2 (BV 9, committed)** — the seven deep-review findings are packages and their fixes land,
  explicitly including the T18 harness and the governed_assets family.
- **O5 (BV 6, uncommitted)** — the pack is republished from the live rows and coverage is checked;
  T18's measurement is `scripts/build-v2-coverage.py --check` (current record: 74 `exists` /
  5 `extend` rows, all 13 destination rows `exists`).

## Demo evidence

- Demo credit `01a22405-c905-7e3f-a670-e5315b10abec`, credited 2026-11-28T21:18:08.642343Z to
  deliverable `01a22405-291a-72f4-9829-d62d4702c217`, on demo cadence
  `01a202a1-f4ee-7acc-8e57-50ac6f0417fd` (kind `demo`, period `tranche-4`, materialised).
- Credit evidence paths: `acceptance/programme/T18.toml`, `docs/evidence/rework/T18.json`,
  `docs/evidence/rework/T18/acts.md`.
- Published evidence output `01a2759a-8b72-7506-b887-7edb91e1813c` and closure review
  `01a275b2-050d-7440-90fa-798c3126adaa`.
- Commands: `python3 scripts/build-v2-coverage.py --check` exits 0 with 13 destination rows
  `exists`; `web.yml` runs the destination specs; `python3 scripts/ci/tests/t18_capability.py`
  measures the declared gate (currently exit 1 with the gaps listed under Inspect & adapt).

## Inspect & adapt

- The project was reopened on 2026-12-16 (version 11 → 12) under the published owner-decision
  delegation `01a2757e-5905-778d-bf46-25155d50a106`: the earlier closure was a re-certification
  shortcut and the declared gate was not discharged by executable evidence. Recorded reopen cost:
  four-state cases for the nine destination specs without them, a real app-driven procedures
  publish path, a real app-driven kata adoption path, and a happy ADM phase-advance assertion.
  Recorded reopen scope: T18 acceptance only — `acceptance/programme/T18.toml` and the
  `apps/web/e2e` destination specs.
- The delivery contract was re-issued (`01a27f93-6aed-7d44-975a-0c39194a0909`, superseding
  `01a23d06-cafb-746b-be63-93a037f8aeaf`, board decision
  `01a27f93-a9c4-7d3c-b1f8-a63be96bf575`) and its Phase-G review recorded
  (`01a27f94-10ba-7d42-bf81-074009ae5d16`, level `consistent`) citing the published delegation
  instead of an unpublished reference.
- The executable capability check `scripts/ci/tests/t18_capability.py` exits 1 naming the
  standing gaps: 9 of the 13 destination specs (portfolio, meetings, programme, adm, documents,
  plan, operations, tools, studio) do not carry the machine-readable
  `[empty]`/`[error]`/`[happy]`/`[refusal]` case convention; `procedures.spec.ts` has no happy
  publish path from the app (only the unreviewed-source refusal); `improve.spec.ts` route-stubs
  `kata.adopt`, so no signed-in tenant drives kata → adoption from the app; `adm.spec.ts` asserts
  only the phase-advance refusal and no successful phase advance. These are the remaining
  acceptance work of issue #2898, not waived clauses.
- The tranche-4 retrospective lesson `01a22211-c87c-797e-868c-0830442f078b` (proposed,
  independent_count 4) records: "A shared target directory can serve a stale rlib from another
  worktree: a 0.4 s 'Finished' build after a merge reused main's conveyor-store and the compiler
  blamed missing modules. Touch the source trees or build from a clean target before trusting a
  compile verdict." Evidence: merges `46f79dc4` and `8bb124ab`, board `bf41733f`,
  `docs/evidence/record/journal.jsonl`.
- This published epic discharges the SAFe §8.2 obligation an active project carries; the open
  package `std-safe-epic-t18:T18` was the absence of this document.

## Links

- Project: `01a20c80-b734-748a-b299-879ea19be681` (`T18`); programme
  `01a1d039-0d24-7d16-ae52-4841e96ccfac`; portfolio `01a2377d-6a8b-7035-a6e1-2ffd1524c337`;
  tranche 4.
- Spec and plan: `docs/SPEC_V2.md` §10.5 and §12 (T18); `docs/plans/T18-real-v2-ui.md`;
  `docs/plans/03-DELIVERY.md`.
- Acceptance: `acceptance/programme/T18.toml`; `scripts/verify-project.py --project T18`;
  `scripts/ci/tests/t18_capability.py`; `docs/evidence/v2-coverage.json`;
  `docs/evidence/rework/T18.json`.
- Governance: delivery contract `01a27f93-6aed-7d44-975a-0c39194a0909`; SoAW
  `01a23d07-1bb2-75b7-80d2-baa21214b0b0`; SoI `01a23f96-1f16-7c21-a69c-1d6228f57280`; Phase-G
  review `01a27f94-10ba-7d42-bf81-074009ae5d16`; baseline `01a22405-2922-7b24-8caf-9a825acc6f07`;
  WBS deliverable `01a22405-291a-72f4-9829-d62d4702c217`; demo credit
  `01a22405-c905-7e3f-a670-e5315b10abec`; delegation `01a2757e-5905-778d-bf46-25155d50a106`.
- Outputs: evidence `01a2759a-8b72-7506-b887-7edb91e1813c`; closure review
  `01a275b2-050d-7440-90fa-798c3126adaa`; project dossier
  `01a2759c-2291-7238-b49b-e96029c362f2`; PI objectives
  `01a27588-0364-7368-a1e5-b38a79d10423`; PI plan `01a27588-05e8-7673-9257-68e9c6ab63dc`.
- Issues: #559 (kickoff / normative spec); #562, #563, #564, #565, #566 (delivery units T18-1 to
  T18-5); #848 (four-state spec test); #2898 (executable acceptance and remaining delivery);
  #784 (programme issue of record).
- Evidence: `docs/evidence/t18-acceptance/` (live writes, read-backs and fresh-snapshot receipt);
  `docs/evidence/v2-coverage.md`.
