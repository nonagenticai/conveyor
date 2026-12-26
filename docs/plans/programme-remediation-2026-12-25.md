---
document: programme-remediation-decisions
title: Programme remediation decision — 2026-12-25
version: 1
status: recorded
category: programme-governance
programme: conveyor buildout
owner: owner
review_date: 2027-01-15
---

# Programme remediation decision — 2026-12-25

- Issue: #3721
- Owner: owner (conveyor programme owner)
- Recorded: 2026-12-25
- Baseline: `origin/main@ec11d5bb4a542c250a3e7f92a4a9a685fcd77f99`; 2026-12-25 evidence audit over live
  snapshot `generated_at` `2026-12-25T11:08:50Z`, `git_sha` `9881ea20ab`; report
  `~/Movies/nonagenticai/programme-status-2026-12-25.html`, ledger
  `/tmp/programme-status-2026-12-25/final-ledger.json`.
- Status: recorded by the owner; the pending operator acts below are not yet executed. The live
  acts are listed with the governed path each one needs.

## Why

The 2026-12-25 evidence audit measured the `conveyor buildout` programme against its own proof
rules: **1 of 83 projects FULLY DONE (T15), 0 of 54 work packages proven**; 43 claimed done with
at least one gate failing, 29 in flight, 5 blocked, 1 not started, 1 superseded, 3 non-programme
rows. 16 of 18 tranches are marked closed while 51 of 61 projects inside them are open; every
review for tranches 0–13 was recorded 2026-12-21 in a 2m47s burst; 174 of 203 dependency edges
have an unclosed prerequisite; 71 of 83 projects have no work package and 9 WBS phases belong to
an unregistered project; 0 of 3,311 run steps carry scenario keys; 2,164 of 2,167 PROVEN output
claims are page-existence checks. The U5 retro-rework built the record around gates that accept
paperwork — file-shape and prose checks, page existence, reviews written after closure.

## Decisions

### R1 — Baseline of record

- Owner: owner (2026-12-25)
- Decision: the 2026-12-25 evidence audit is the programme status baseline of record. No label,
  closure row, review or studio figure that contradicts it is evidence of progress.

### R2 — The nine-gate done standard

- Owner: owner (2026-12-25)
- Decision: a project is **FULLY DONE** only when independently verified at a current live
  snapshot (`generated_at` + `git_sha`) against these nine gates; everything failing any gate is
  open.

1. **G1 Scope baseline approved** — covers every requirement/ADR/benefit/declared output it owns;
   every declared output has ≥1 work package; every work package has a BDD spec (story, Gherkin
   `@verify` per scenario, INVEST DoR, per-scenario DoD) and typed dependency edges; coverage is
   machine-checked.
2. **G2 Acceptance manifest green** at the snapshot `git_sha` with behavioural checks: every
   scenario has an executed run whose `scenario_keys` carry its `@verify` id; a live surface has
   a live-probe receipt; code has the CI conclusion at the merge SHA; no file-existence or
   file-shape check counts as acceptance.
3. **G3 Work packages accepted** with verified per-scenario DoD; evidence exists on `origin/main`;
   every scenario run is green.
4. **G4 Claims PROVEN** in the regenerated ledger; no page-existence proof counted.
5. **G5 Conformance clean** — 0 P0/P1 gaps attributable, fresh read-only audit.
6. **G6 Closure truth** — published closure review `Open items: None`, closure gate approved by a
   distinct approver, no open closure item, no open card or run.
7. **G7 Merge-SHA CI green** for the implementation commits.
8. **G8 Order** — every `needs` prerequisite FULLY DONE; project in the authorised active tranche;
   tranche review recorded before the tranche state moved.
9. **G9 Benefit measurement** — recorded for every benefit the project's outputs contribute to.

### R3 — Supersession of the conflicting 2026-12-22 decisions

- Owner: owner (2026-12-25)
- Decision: the 2026-12-22 programme-governance decisions
  `docs/plans/programme-governance-decisions-2026-12-22.md` **D1** (tranche 15 review = continue)
  and **D2** (tranches 16 and 17 authorised) are superseded wherever they conflict with this
  record: under the remediation tranches 15 and 17 do not stay authorised ahead of the sequence,
  and the sequence restarts at tranche 0. The rest of the 2026-12-22 record remains history and
  is not edited.

### R4 — Closure evidence void

- Owner: owner (2026-12-25)
- Decision: the 16 tranche reviews recorded 2026-12-21 for tranches 0–13 (one 2m47s burst) and
  the tranche-1 placeholder document id are void as closure and authorisation evidence. They are
  kept as history, never deleted; each tranche gets a real review when its remediation completes.

### R5 — Reset the record to what is proven

- Owner: owner (2026-12-25)
- Decision: the live record is reset to proven state by governed acts (history forward-only):
  the 16 closed tranches and the two authorised tranches return to the remediation sequence
  (tranche 0 authorised first); the 10 closed projects are reopened unless they clear the nine
  gates; accepted WBS nodes are re-adjudicated (the 4 PLATFORM narrative-evidence work packages,
  the 6 `/tmp`-evidence deliverables and the P0 bare-UUID deliverable return to `open`); the 9
  orphan WBS phase nodes are assigned or cancelled; the two probe rows are archived as
  non-programme; the CODING-DRILL/BLOG-PROGRAMME membership swap is fixed to match the project
  row and ADR 0035; the claims ledger, closure ledger, design-pack snapshot and progress record
  are regenerated from live evidence.

### R6 — One active tranche, in dependency order from tranche 0

- Owner: owner (2026-12-25)
- Decision: remediation runs tranche by tranche in numeric order from **tranche 0** (which
  respects all 203 dependency edges), within a tranche by `needs`. Only the active tranche is
  authorised; no new programme unit is opened outside it; work already in flight elsewhere is
  salvage material for its tranche and earns no acceptance before its turn.

### R7 — Re-establish the scope before execution

- Owner: owner (2026-12-25)
- Decision: before any execution in a tranche, every project in it re-baselines its scope from
  its requirement sources — outcome and boundary, declared outputs, work packages (user story,
  Gherkin `@verify` scenarios, INVEST DoR, per-scenario DoD, WSJF inputs, typed edges, trace to
  requirement/benefit ids) — with machine-checked coverage and a recorded reconciliation
  (salvage / gap / blocked on a decision). The baseline is approved by a distinct approver
  before execution starts.

### R8 — Repair the gates before the first tranche gate

- Owner: owner (2026-12-25)
- Decision: the proof gates are repaired before the first tranche gate: behavioural acceptance
  checks (scenario run keyed by `@verify`, live probe receipt, CI at merge SHA, scope coverage);
  sequencing conformance rules (closed tranche with open projects, authorisation without a
  review, prerequisite not done, accepted WBS without verified DoD); claims PROVEN only by a
  probe that proves the claim; the studio completion metric computed from verified evidence; the
  tranche exit enforced by `scripts/check-tranche-exit.py`.

### R9 — No deferrals

- Owner: owner (2026-12-25)
- Decision: `docs/decisions/0012-no-deferrals.md` stands. No waiver, `[[allow]]` or dated
  residual is a disposition; a claim that cannot be proven on a surviving system is corrected to
  what the system can prove. A receipt is fresh only at the snapshot `git_sha`.

## Pending operator acts

- **No governed action reopens a tranche.** The live registry has no `tranches.reopen`;
  `tranches.update` edits plan fields only and carries no `state` field; `tranches.review`
  refuses a closed tranche (`tranche_not_reviewable`); `tranches.resume` moves only `paused` →
  `in_review`. A governed tranche reopen/reset action or an approved change request is required
  before the R5 tranche reset can be recorded through the engine. Direct database writes are out
  of scope.
- **Conformance-baseline acceptance.** New P0/P1 conformance rules will fire on the existing
  record; the strict conformance gate (`scripts/ci/conformance-gate.sh`, record
  `docs/evidence/conformance-baseline-blocker.json` from #3002) fails on any new or worsened
  P0/P1 gap outside the accepted baseline. The owner's acceptance of the remediation baseline for
  the measured snapshot (or closure of the gaps) is required before the strict gate can pass at
  the repaired standard. **Resolved 2026-12-25 (#3731):** the conformance-baseline acceptance was
  executed for the superseding 2026-12-25 snapshot (`docs/evidence/conformance-baseline.json`,
  52 P0/P1 gaps accepted: 17 P0, 35 P1) and the `conformance-baseline-blocker.json` record was
  withdrawn.
- **Project reopen and WBS reset** act through `projects.reopen`, `wbs.update` and
  `projects.programme_meta`; every act carries this record as its `decision_ref` and is read back
  before it is reported.
