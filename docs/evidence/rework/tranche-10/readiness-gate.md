# Tranche-10 readiness gate — measured 2026-11-28 (second review round)

**Execution (2026-11-30).** The live run is recorded in `execution-live.md`: tranche 10 was
authorised by the tranche-9 review `01a22b4a-01d3-7976-b598-371487f880e3`, the journal was
promoted (ten acts; one historical `tranche-authorise:4` refused 409 as non-replayable), the
dry run was `S12 DRY / T5 DRY`, the factory ran live with T5's closure gate decided at step 11,
and both receipts re-render green at `3323818ee` with `check-tranche-exit --tranche 10` exit 0.
The register's three T5 code packages were recorded resolved with their merged commits and
executable tests; the detail and the exact ids are in `execution-live.md`.

snapshot: `/tmp/snap-10` — 15 JSON files plus `register.js` and `snapshot.js`, 987 published
output pages, taken from `issue/964-tranche-10` at
`5389ef2b6ae1a8e38767ce7bed16d629f5fb8eb8` (the commit that lands the readiness set, both packs and
T5's pin). The manifest's `generated_at` is `2026-11-28T16:09:13.158006Z`; it is **not** the run
clock — the product derives it from the newest `updated_at` among the `documents` artefacts
(`crates/pack/src/snapshot.rs::snapshot_generated_at`), so it pins the artefact set, not the
instant. The review rounds' edits (packs, manifest, durable inputs) post-date the snapshot; no pack
fact (ids, WSJF, published documents) changed, so every gate below was re-run against the same
snapshot after the edits. The corrected PI meta/objectives and lesson inputs compose at the
execution's re-promotion; the 16:09 readbacks still carry the earlier text and the corrections table
records the old → new. The second round measured S12's gate at main's `9ef678e0f` (#965 closed),
authored S12's closure and closure review, and corrected every claim that still deferred to #965;
the snapshot's registry predates that merge, so its two S12 closure packages still read open — the
execution's re-snapshot and the factory carry them.

The branch base is `main@ea03b188a`; `origin/main` has since moved to `491be125e`, and to
`a4d049ee7` with #974's automated registry refresh as this round closed (generated data only; no
spec, seed or acceptance input). In that range
#965 landed (PR #973, `9ef678e0f`, +451/−6 across 12 e2e specs, adding
`apps/web/e2e/eval-run.spec.ts`), alongside #970 (T13's SoAW), #971 (S15's memory write) and #942
(the automated registry refresh). The spec files are exactly the input S12's gate measures, so the
first round's "no spec changed" note is superseded: the `ea03b188a` audit stands as the historical
baseline and the `9ef678e0f` measurement below is the gate's current reading. No parity, standard,
register, manifest or seed input changed. The execution slice merges/rebase before its re-snapshot.

## Content packs

```
rework-content-check: S12 content is consistent with the facts
exit=0
rework-content-check: T5 content is consistent with the facts
exit=0
```

Commands (all at the pinned snapshot):

- `python3 scripts/rework-content-check.py --project S12 --content docs/evidence/rework/tranche-10/rework-content-S12.json --snapshot /tmp/snap-10/data --wsjf 8,7,6,8 --closes true`
- `python3 scripts/rework-content-check.py --project T5 --content docs/evidence/rework/tranche-10/rework-content-T5.json --snapshot /tmp/snap-10/data --wsjf 9,6,9,13 --closes true`

Each pack carries the seven A–D artefacts in the standard's order, the five registers, the charter,
the Statement of Architecture Work, the delivery contract, the Phase-G review, both declared output
bodies **and the four delivery documents plus the four close-gate documents** — nine documents each
(the v4 set). The review round brought the documents up to the standard's own skeletons: the DoD
now carries one row per scenario with its command, result, date and commit; the user-stories and
acceptance-criteria Scenarios are Gherkin with `@verify` ids; the AC Results are a per-criterion
table; the DoR Dependencies are the typed table; the architecture-artifact index is a seven-row
table. Both packs carry `closure` and `closure_review` (S12's follows #965's closure; see below).

## S12's gate — met at `9ef678e0f`; the closure and its review authored

S12's project gate is: every spec asserts empty state, error state and happy path — a spec that
only asserts the happy path fails review — and the coverage table has no orphan.

- **Coverage half met.** `python3 scripts/check-parity.py --require-native` → `parity: OK: 2d7b93c56a07
  signed, 1300 rows (used 218, rare 295, unused 543, dropped 244); native map present`, re-run green
  on this branch tree.
- **State half met at `9ef678e0f`.** The `ea03b188a` audit (kept as the historical baseline) found
  ten specs carrying all three states; three happy-path-only (`board`, `prompt-audit`, `eval-audit`);
  six missing an empty state (`shell-login`, `cockpit`, `benchmarks`, `improvement`, `eval-interop`,
  `process-map`); two rendering no refusal (`copilot`, `inference-usage`); and screen 16 (eval run)
  without a dedicated spec. PR #973 (commit `9ef678e0f`, merged 2026-11-28T18:28:57Z) repaired every
  one from the assertion bodies — each now asserts its screen's own empty state, a screen-rendered
  error or refusal, and its happy path — and added `apps/web/e2e/eval-run.spec.ts` as screen 16's
  dedicated spec. The suite is 52 spec files, 22 for the declared rows.
  - Recorded caveat: the empty-state tests in `shell-login`, `benchmarks`, `improvement` and
    `process-map` are `test.skip(!isDevAuth())` — the deployed suite has one principal, so the
    second-principal (`fr-test`) empty tests run only in the dev-auth suite, which is the mode the
    S12 gate command itself runs (`DEV_AUTH_TOKEN`). The skip is the environment's, stated in the
    test, not a gap papered over.

Because both halves are met, **S12's pack now closes**: it carries `closure` and `closure_review`,
the checker passes with `--closes true`, `closes_project` returns true (the manifest has no project
pin and all 15 linked issues are CLOSED at `5389ef2b6`), and the factory's steps 3/8/11 declare,
publish and decide. The two record P1s (`closed_without_closure_review`,
`closure_outputs_undeclared`) still read open at the pinned snapshot — its registry predates #973 —
and clear at the factory. The preview's record checks therefore stay red at the pin; they are the
factory's acts, not the pack's.

## T5's manifest — three changes, all recorded

T5 is a closing member of the tranche (S12 is too now, since #965 met its gate). Its manifest had
one recorded change before the first round (the pin); the review adds the two closure checks a
closing member must run, and the execution rewrites the gate statement to the accepted form the
closed project requires.

1. **The pin is aligned, not weakened.** `T5-project` expected `active` while the record row was
   `closed`; it now states `closed`, the record's measured status, and `rework-batch.py::closes_project`
   returns true. A failed close reddens the check. Evidence: `t5-pin.json`.
2. **Two closure checks are added**, mirroring the closed S12 and S13 exemplars: `T5-closure-outputs`
   (`meta.closure_outputs=["closure-review"]` and the declared category published) and
   `T5-closure-gate` (the latest approved closure gate carries an approve decision by an approver
   other than the requester, targeting this project). The manifest now has 17 checks, all named in
   `gate_checks`. (`S20.toml` pins `active` and carries no closure checks, so the tranche-9 S20 is
   not an exemplar for these two.)
3. **The gate statement is rewritten to the accepted form.** The manifest said "T5 is NOT built,
   and its acceptance — `SPEC_V2` §12: … — is the condition on which it may be closed, not a claim
   that it is met." With the project closing, that sentence would be false in the acceptance
   record itself; it now reads "T5 is accepted when `SPEC_V2` §12's T5 acceptance is met: …",
   mirroring `S12.toml`'s accepted form. This is prose only: `gate_checks` changes solely by the
   two closure checks above, and no check is removed or downgraded. Evidence: `t5-pin.json`
   (`gate_statement`).

Readbacks:

```
$ python3 -c 'import importlib.util; spec=importlib.util.spec_from_file_location("rb","scripts/rework-batch.py"); m=importlib.util.module_from_spec(spec); spec.loader.exec_module(m); assert m.manifest_status("T5")=="closed", m.manifest_status("T5"); print("T5-project pin: closed")'
T5-project pin: closed

$ python3 -c 'import importlib.util,json; spec=importlib.util.spec_from_file_location("rb","scripts/rework-batch.py"); m=importlib.util.module_from_spec(spec); spec.loader.exec_module(m); c=json.load(open("docs/evidence/rework/tranche-10/rework-content-T5.json")); print(m.closes_project({"key":"T5","meta":{"issues":[77,653]}}, {77:"CLOSED",653:"CLOSED"}, c))'
True
```

At the pin `T5-closure-outputs` **passes** (`1 closure outputs published`, document
`01a21219-ccba-7349-ad69-53093e798c8c`, "Closure review — T5 Kata", 2026-11-25) and
`T5-closure-gate` **fails** (`no approved closure gate for the project`). The factory's step 11 is
the route: it reopens the row (step 1), declares the closure outputs (step 3), publishes the
retrospective closure review (step 8), and requests and decides the closure gate by a distinct
approver before closing. `rework-project.py` refuses a close without `content.closure` and
`content.closure_review`, which the pack carries.

T5's three CODE packages (`v1-p119-1`, `v1-p93-1`, `v1-w1b-3`) are carried by #962, #975 and #976
respectively (the owner's 2026-11-28 split); #962's `v1-p93-1` landed at `8588c1edf` (PR #978).
Both #975 (PR #988) and #976 (PR #1001) landed on 2026-11-29; the execution records the three
measured resolutions in `docs/evidence/v1-conformance-findings.json` (commit, executable test and
PR check result — detail in `execution-live.md`).

## Record readiness (replay record, schema 110)

- Four `programme_cadence` rows at `period='tranche-10'`: `pi` `01a222e3-61b5-75f3-b122-75c8af9d859d`
  (version 3), `refinement` `01a222e3-86d4-7812-9ab1-1f550a3c603c` (version 3), `demo`
  `01a222e3-8768-7b1b-8100-6ce2601faae2`, `retro` `01a222e3-87fb-72ce-b917-493ac7487a89`.
- The `pi` row carries `meta.pi_plan` (scope S12/T5, capacity, WIP limits, four objectives, four
  dependency edges) and `meta.documents`: `pi-plan` `01a222e3-9670-70fc-8280-50493a8dfbab`,
  `pi-objectives` `01a222e3-c641-7359-95fc-2faea4f9198d` — both published, **P0-scoped**
  (`01a1dcb8-d24b-76de-b901-56fd56e001bc`) and `unit` `tranche-10`, read back from `outputs.js`
  (`evidence/pi-documents-unit.md`).
- The `refinement` row carries `meta.refinement.wsjf_inputs` — S12 8/7/6/8, T5 9/6/9/13 — matching
  the two packs' WBS integers and the `--wsjf` each checker ran with.
- The PI-plan gate is `approved` (approval `01a222e4-408d-7d71-9931-913ecdfc054c`, gate
  `cadences.approve_plan`, status `approved`) as a `rule` decision under the standing delegation
  `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; the `pi` row's own state stays `awaiting_approval`, as
  tranche 9's does. The readback surface is `cadences.json`'s `plan_approval` object: the snapshot's
  `work.json` does not project programme-level `cadences.approve_plan` approvals — its approvals
  are project- and card-scoped, plus one `tranches.review`. The execution's re-promotion re-reads it
  live.
- The tranche lesson `01a222e4-bd0d-7bfb-b7de-976b5ee29493` is linked to the retro cadence with
  `independent_count=2` (anchors `scripts/rework-content-check.py` and `seed/output-standard.json`).
- Ten readiness acts are journaled (`docs/evidence/record/journal.jsonl`, 524 entries,
  `promote-record.py --check` green), with their inputs under `docs/evidence/record/inputs/tr10/`.

The snapshot assertion in the issue's P1.1 passes:

```
python3 -c 'import json; d=json.load(open("/tmp/snap-10/data/msp.json")); c={x["kind"]: x for x in d["cadences"] if x.get("period")=="tranche-10"}; assert sorted(c)==["demo","pi","refinement","retro"], sorted(c); w=c["refinement"]["meta"]["refinement"]["wsjf_inputs"]; assert w["S12"]=={"business_value":8,"time_criticality":7,"risk_reduction":6,"job_size":8}; assert w["T5"]=={"business_value":9,"time_criticality":6,"risk_reduction":9,"job_size":13}; assert c["pi"]["meta"]["documents"]; assert any(l.get("cadence_id")==c["retro"]["id"] and l.get("evidence") for l in d["lessons"]); print("tranche-10 readiness: ok")'
tranche-10 readiness: ok
```

### Record transport — the replay copy has been reset

The readiness was written to the replay copy at `127.0.0.1:55458` and pinned at 16:09. Measured
again at 2026-11-28: the `conveyor` database was recreated at `17:04:57` (its `base/<oid>/PG_VERSION`
mtime, read as the postgres superuser; `pg_postmaster_start_time()` is 2026-11-26 07:39:38, so this
is a database-level restore, not a cluster restart). Its cadence periods are `2026-PI-T19F`,
`0`–`5` and `13`; **no tranche-10 row survives** (none of the four cadence ids resolves). The
`conveyor_runtime` role cannot read `pg_stat_file`, so the absence is the reproducible observation:

```
$ docker exec conveyor-restore psql -U postgres -d conveyor -Atc \
    "select period, count(*) from programme_cadence group by period order by period;"
2026-PI-T19F|1
tranche-0|4
tranche-1|4
tranche-2|4
tranche-3|4
tranche-4|4
tranche-5|4
tranche-13|4
```

Reading the record requires `SET app.current_tenant='01a1cf6d-23af-7e0e-8b07-89c8f06bafb4'`
(RLS is forced).

The durable record is the journal plus the `inputs/tr10/` files. `promote-record.py --apply` replays
`cadences.create`, `documents.compose` and `cadences.approve_plan`; `documents.update` is
unreplayable and must not be used. **The execution's first step is therefore**: re-establish the
record from the baseline, replay the journal, and re-read the four cadences, the two PI documents,
the plan approval and the lesson on a fresh snapshot — only then run the factory dry run. Running
the dry run against the current 55458 copy would fail on `pi_cadence`/`pi_plan`/`pi_objectives` and
misread as a pack defect.

### Corrections (2026-11-28 review)

The review corrected the durable inputs below; the 16:09 snapshot's published copies still carry the
earlier text and are superseded by the re-promotion:

| input | old | new |
|---|---|---|
| `tr10/cadence_tranche-10_pi_meta.json` O1 | "S12 is accepted and closed through its closure gate with a published closure review and named closure outputs." | "S12's record is complete and its gate gap is named; its closure is deliberately not authored while the gate's state half is partial and #965 carries the repair." |
| `tr10/document_pi-plan_tranche-10.json` WSJF | `= 2.6` / `= 1.85` | `= 2.63 (21/8)` / `= 1.85 (24/13)` — one consistent two-decimal display |
| `tr10/document_pi-objectives_tranche-10.json` O1 | "All nine documents are authored, both declared outputs published…" | "The pack authors all nine documents and both declared outputs… the factory publishes the outputs at execution." |
| same O2 | "Before #962, the receipt's red is exactly those three packages." | "The three CODE packages keep the receipt's `T5-rework` check red; the preview's other reds are the rows the pack's act creates." |
| same Business value | prose only | "Planned business value per objective, typed as an integer: O1 8 · O2 9 · O3 8 · O4 8 (O4 uncommitted)." |
| `tr10/lesson_tranche-10_k1.json` | "Tranche 9's packs carry only the architecture-artefact index" | "The tranche-9 preparation initially carried only the architecture-artefact index and its evaluation added the missing documents" |

Second round (after #965 closed at 2026-11-28T18:28:59Z; these supersede the first table's "new"
column for the rows they touch):

| input | old | new |
|---|---|---|
| `tr10/cadence_tranche-10_pi_meta.json` O1 | "its closure is deliberately not authored while the gate's state half is partial and #965 carries the repair." | "its gate is met: #965 (PR #973) repaired the state half at `9ef678e0f`, and the closure and its review are authored in the pack." |
| `tr10/document_pi-plan_tranche-10.json` O1, O4, Plan, Evidence | closure "deferred to #965"; exit after "#962 and #965 have landed" | the closure authored because #965 met the state half; the exit after #962 and both closure gates; the S12 checker `--closes true` |
| `tr10/document_pi-objectives_tranche-10.json` O1, O4, Measurement, Evidence | "state half is measured partial and carried by #965" | "met at `9ef678e0f` by #965 (PR #973), and the closure and its review are authored in the pack"; the per-spec read at `9ef678e0f` is the instrument |
| `tr10/cadence_tranche-10_refinement_meta.json` why, S12 roster | "T5 is the tranche's only closing pack"; the two closure P1s "stay open until #965 lands" | "T5 is a closing pack too"; the two closure P1s clear at the factory's steps 3/8/11 |

The PI documents were authored after the spec audit moved S12's closure to #965; there was no
post-compose `documents.update` act. The earlier "both were corrected" was a wording error, now
fixed.

## The open packages and the route that clears each

| scope | P0 | P1 | cleared by |
|---|---|---|---|
| S12 | 1 | 4 | `project_in_unauthorised_tranche` by authorisation only; `unpublished_declared_output` and `mandatory_artefacts` by the pack's documents, outputs and close-gate set; `closed_without_closure_review` and `closure_outputs_undeclared` by the factory's steps 3/8/11 — the closure and its review are now authored, #965 having landed at `9ef678e0f` |
| T5 | 1 | 5 | `project_in_unauthorised_tranche` by authorisation only; `contract_missing` and `mandatory_artefacts` by the pack; the two closure checks by the factory's steps 3/8/11 (the output already passes); `v1-p119-1` by #976, `v1-w1b-3` by #975, and `v1-p93-1` by #962 (landed at `8588c1edf`) |
| `tranche-10` | 0 | 2 | `pi_cadence_missing` and `backlog_refinement_missing` by the four cadence rows and the refinement record above |

The P0 is not a pack's to discharge: only the programme owner's gate decision authorises the
tranche, and the package clears when the audit next reports on an authorised tranche.

## Batch gate — the expected authorisation precondition

```
$ python3 scripts/rework-batch.py --tranche 10 --snapshot /tmp/snap-10/data \
    --content-dir docs/evidence/rework --journal docs/evidence/rework/batch/tranche-10.jsonl --dry-run
tranche 10 is 'planned'; only authorised/closed/in_review may be reworked
exit=1
```

(the refusal is on stderr; stdout is empty, so a check that captures only stdout sees nothing)

This is the **only** refusal: `rework-batch.py::ensure_authorised` refuses a `planned` tranche
before it reads the roster or the packs. #755 records the tranche-9 review and authorises tranche 10;
after authorisation and the record re-promotion, the same command must exit 0 with S12 and T5
reported **`DRY`** — a dry run writes no journal, and `PREFLIGHTED` is the real run's journal state.

## Receipt previews at the pin

Both previews were written with `/tmp/tr10/env` sourced (so the charter check can reach the record
through `PROGRAMME_RECORD_LOCAL_BIN`) and `--evidence-dir /tmp/tr10/verify` (never into the repo's
evidence directory). `T5-charter` is a `command` check: it reads the live store, not the snapshot,
so that one row is a live read; the rest are snapshot checks. The previews are the factory's to
replace; what the factory clears is **not claimed here**. Both were re-run at the second-round head
and return the same lists: S12 12 failures, T5 11 (`T5-closure-outputs` passing). The docs index was
regenerated after this file's edits (`build-docs --check` 567/0).

- **S12 — 12 failures at the pin, every row named**: `S12-baseline`, `S12-charter` (`no charter asset`),
  `S12-closure-outputs`, `S12-contract`, `S12-review`, `S12-closure-gate`, `S12-wsjf`,
  `S12-demo-credits`, `S12-artefact-standard`, `S12-rework`, `gate`, `closed-on-red`. The two
  closure P1s read open at this snapshot because its registry predates #973; the pack now carries
  the closure and its review, so the factory's steps 3/8/11 clear them, and the rest are rows the
  pack's act creates. `S12-project` passes on the row whose pin is absent. The content checker,
  which the preview does not read, passes with `--closes true`.
- **T5 — 11 failures, every row named**: `T5-baseline`, `T5-charter` (`no charter asset`),
  `T5-contract`, `T5-review`, `T5-closure-gate` (no approved closure gate yet), `T5-wsjf`,
  `T5-demo-credits`, `T5-artefact-standard`, `T5-rework`, `gate`, `closed-on-red`. Passing:
  `T5-project`, **`T5-closure-outputs`** (`1 closure outputs published`), `T5-waivers`,
  `T5-pi-cadence`, `T5-pi-plan`, `T5-pi-objectives`, `T5-lessons`, `T5-product`. `T5-rework` names
  the three CODE packages among six unresolved P0/P1 packages.

The exit gate refuses too, as a preparation must: `python3 scripts/check-tranche-exit.py --tranche 10
--snapshot /tmp/snap-10/data --json-out /tmp/tr10/tranche-exit-preview.json` → exit 1, with both
members `stale` — their 2026-11-25 receipts (`37f99108`) are read against the `5389ef2b6` pin. The
execution slice replaces them at one sha once #975 and #976 land (#962 landed at `8588c1edf`) and both
closure gates are decided.

## Delivery gates

```
python3 docs/design/scripts/build-docs.py --check        -> check-docs: 567 sources, 0 failure(s)
node docs/design/scripts/check-docs.cjs                  -> check-docs: 12 checks passed
node docs/design/scripts/check-data.cjs                  -> check-data: 48 checks passed
python3 scripts/promote-record.py --check                -> 524 entries; journal is well formed
python3 scripts/ci/board.py --repo nonagenticai/conveyor --dor 964     -> ready, exit 0
python3 scripts/ci/board.py --repo nonagenticai/conveyor --contract 964 -> complete, exit 0
git diff --check                                         -> clean
```

## Review round — findings and dispositions

The review round (2026-11-28) was an independent agent pass over the preparation: MSP/PMO,
TOGAF/S12, TOGAF/T5, standards/quality and SAFe/benefits, plus direct verification of each claim
against the repo, the snapshot and the live record. It accepted and fixed:

- **T5's closing manifest** now checks the closure outputs and the closure gate (S12/S13
  precedent), and the stale "T5 is NOT built" gate text is corrected.
- **The record transport** is now written down: the replay copy was reset, the journal is the
  durable record, and execution must re-promote before the dry run.
- **The PI meta/objectives/lesson inputs** are corrected (S12-closed claim, published-output claim,
  three-package prediction, integer business values, the stale tranche-9 comparison).
- **The packs meet the standard's skeletons**: per-scenario DoD rows, Gherkin `@verify` scenarios,
  per-criterion AC results, typed DoR dependencies, seven-row artefact indexes.
- **T5's factual fixes**: A1–A5 name `kata_gets`; the charter has five acceptance rows; the closure
  review records A6–A8 as not met (#962, #975, #976) and conditions the close; the closure-review double count
  and the #755/#526 reference are reconciled; PG-3 carries a remedy, owner and reassessment.
- **The evidence is re-runnable**: exact pin/assertion commands, `t5-pin.json`,
  `evidence/pi-documents-unit.md`, every preview row named, board.py in the gate.

Findings checked and rejected (with the evidence):

- S12 A1's "screen 16 shares `evals.spec.ts`" is **true** (#965's audit); the gap is the dedicated
  spec, not the sharing.
- S12's DoR `B6` is the programme benefit; `S12-B2` is the pack-local row; no correction.
- 46 screen modules is correct: the 49 `.rs` files include `mod.rs`, `v2.rs` and `v2_data.rs`.
- `prompt-audit` is happy-path-only by the audit's rule: its refusal-titled test asserts only the
  picker's visibility.
- `review.evidence`'s delegation is added by `rework-project.py` step 9; the pack now also states it
  for self-containment.
- The nine documents are not in `docs/design/docs/`: publishing is the factory's act, refused for a
  `planned` tranche; `build-docs --check` is green.
- Tranche 7's S16 pack has the same empty DoD; that is precedent, not conformance.

## Second review round (2026-11-28, after #965 closed)

Four agent reviews ran against the moved world: a per-spec read of #973's assertion bodies, a
stale-claim inventory of every "#965" citation, an independent T5 pack and manifest re-audit, and a
plan-level stress-test of the S12 closure design. Each finding was re-checked against the repo
before it entered the fix list.

- **S12's gate measured met at `9ef678e0f`** (the per-spec read above), and **S12's closure and its
  review are authored**; the checker passes with `--closes true` and `closes_project` returns true.
- **Every stale #965 deferral is corrected** — in the S12 pack (~25 sites), the four durable record
  inputs, the issue and this gate; the `ea03b188a` audit and the 16:09 snapshot remain as dated
  history.
- **T5's five re-audit findings are fixed**: the `evidence_output` verification lists all five gate
  suites; the DoR's duplicate `related #755` becomes `acceptance-blocked-by #755`; the SoAW and the
  SoAW document say A1–A5 by test and A6–A8 to create; the requirements catalog gains R1's
  `kata_gets` and R4's flat-result tests; the closure review's Open items no longer names S12's
  #965 as outstanding.
- **The S20 precedent claim is withdrawn**: `S20.toml` pins `active` and carries no closure checks.
- **The replay list is named in full** in the transport section (`cadences.create`,
  `cadences.update`, `documents.compose`, `documents.publish`, `cadences.approve_plan`,
  `lessons.propose`); `documents.update` remains unreplayable.

Findings checked and rejected:

- "S12's closure cannot be authored because the pinned snapshot predates #973" — rejected: the
  closure's evidence is dated at `9ef678e0f`, the record's own closure checks stay red until the
  factory, and the execution's re-snapshot carries the merge. The frame is stated, not hidden.
- "The dev-auth-gated empty tests make A5 false" — rejected as stated: the tests assert their
  states and run in the gate command's own mode; the limitation is recorded in the closure review's
  A5 row and the DoD rather than waived.
- "T5's `related | #965` row must be removed" — rejected: a related edge does not expire; only the
  duplicate `#755` row was wrong.

A fresh `validator-deep` reproduced every gate above and returned **YES**; its two minor findings
were fixed before the commit: the two PI documents' O1 headings now read "its gate is met and its
closure is authored", and the origin/main note names `a4d049ee7` (#974's generated-data refresh).

## Third review round (2026-11-28, after the owner split #962)

The owner split T5's three code packages into three units on 2026-11-28, recorded in the three
bodies: **#962** `v1-p93-1:T5` (the run-pinned instrument digest; PR #978 open at measurement),
**#975** `v1-w1b-3:T5` (the kata tenant and its adoption gate; branch `3301831d`) and **#976**
`v1-p119-1:T5` (the contract-test instrument class and the schema-drift kata; branch `c5260978f`).
All three were open at measurement. The lane's previous head attributed all three to #962; this
round corrects every carrier claim and A8's test target.

- **Carrier claims corrected** in the T5 pack (charter, SoAW and its document, user stories,
  acceptance criteria, the DoR's Small paragraph and Dependencies rows, the DoD, the requirements
  catalog, the risk and issue registers, the delivery contract's compliance, the Phase-G note, the
  project brief, the evidence output, the closure and the closure review), the S12 pack's related
  row, the authored PI plan/objectives and refinement record, the four durable inputs and the issue.
- **A8's test target corrected**: #976 defines
  `crates/actions/tests/kata_contract_instrument.rs::a_schema_drift_opens_a_kata_with_a_contract_instrument`,
  not `kata_drift.rs`; the requirements catalog, the user-story Gherkin, the acceptance-criteria
  command, the DoD rows and the closure review now name the carrying unit's file. A6
  (`eval_instrument_digest.rs`) and A7 (`kata_tenant.rs`) already matched #962's and #975's own
  definitions.
- **The authored PI bodies had been left at the first round's text** while the inputs were
  corrected in round 2 (the body files are `cadences-plan.json`'s `body_file`s, so a re-compose
  would have written the old text back). They now carry the corrected text, identical to the
  inputs: the PI plan's O1/Plan/O4/Evidence, the objectives' O1/O4/Measurement/Evidence, and the
  refinement record's `why`, re-estimate and `scale.T5`.
- **`cadences.json` remains the dated 16:09 readback** of the record as written before the
  corrections; it is not edited, and the tables record the old -> new.

| input | old | new |
|---|---|---|
| `tr10/cadence_tranche-10_pi_meta.json` O2 | "its receipt is green once #962's three CODE packages land." | "its receipt is green once the three code units (#962, #975, #976) land." |
| `tr10/document_pi-plan_tranche-10.json` O2, O4, Plan, Evidence | T5's code "#962"; exit after "#962 and #965" | the three code units #962/#975/#976; exit after the three and both closure gates |
| `tr10/document_pi-objectives_tranche-10.json` O2, O4, Measurement, Evidence | T5's code "#962" | "T5's code half is #962, #975 and #976" |
| `tr10/cadence_tranche-10_refinement_meta.json` why, re-estimate | "the three CODE packages (#962)"; re-estimate "now carried by #962" | "(#962, #975, #976)" |
| `pi-plan.json`, `pi-objectives.json` (authored bodies) | first-round text (closure deferred to #965; code "#962") | the corrected input bodies |

**The instrument is structural, not semantic**: `rework-content-check.py` exits 0 for the
pre-split pack too (HEAD's text, with the sole carrier #962 and A8 naming `kata_drift.rs`, also
passes), so the carrier truth rests on the audit above, not on the checker's exit.

Measured at the round's head: both content checks exit 0 with `--closes true`; the previews
reproduce S12 12 failures and T5 11 (`T5-closure-outputs` passing); the batch dry run refuses with
exactly the planned-tranche line; the exit gate refuses with both receipts stale; board.py 0/0;
`build-docs --check` 567/0; `check-docs` 12; `check-data` 48; `promote-record --check` 524;
`git diff --check` clean.

## Fourth review round (2026-11-29, after #962 landed)

Measured 2026-11-29. **#962 closed at 2026-11-28T20:58:29Z; PR #978 (head `28889b9ed`) merged
at `8588c1edf` (20:58:28Z)**; the PR's checks were 19 passing and 2 skipped. A6's exact predicted test,
`crates/actions/tests/eval_instrument_digest.rs::a_completed_run_pins_the_instrument_it_measured`,
is on `main@19042b246`; the unit's own DoD records 6 passed / 0 failed at `28889b9ed` (PR #978).
The other two carriers are unchanged and still open: **#975** at `issue/975-kata-tenant` @
`3e2116f86` (its test `kata_tenant.rs::a_systemic_kata_opens_in_the_kata_tenant` present; its
handoff waits on #976's `0112` for the ledger vector) and **#976** at
`issue/976-kata-contract-instrument` @ `c5260978f` (its test
`kata_contract_instrument.rs::a_schema_drift_opens_a_kata_with_a_contract_instrument` present);
neither has a PR. All three predicted targets now exist in code — A6 on main, A7/A8 on their
branches — so the acceptance table is verified against files, not only the issues' text.

`origin/main` moved from `a4d049ee7` to `19042b246`: six commits — #978, #983 (the lane cap),
#982 (the chooser) and three automated registry refreshes (#977, #984, #985). No spec, seed,
standard, manifest or acceptance input changed; the refreshes are generated data. The execution
slice still merges/rebase before its re-snapshot. The authorisation chain is unchanged:
#854 (tr4→5, PR #986 open), #958 (tr5→6) and #959 (tr6→7) are open; #755's P1 waits on #959 and
its later slices review tr8–tr12, so the tranche-9 review that authorises tranche 10 is still
several slices away.

The rework register is derived, not stored: `scripts/rework_register.py` re-runs the conformance
audit at the snapshot, and `check_rework_resolution` skips only a package whose derived status is
`resolved`/`closed`. So the merge does not itself resolve `v1-p93-1:T5`; the package clears when
the execution's re-derived snapshot reports it, which is the same instrument the receipt already
uses. The pinned preview therefore still names all three packages — that is the pin, not a pack
defect.

Corrections (old → new):

| input | old | new |
|---|---|---|
| `rework-content-T5.json` charter, SoAW text and document, requirements catalogue and its intro, user stories, acceptance criteria (Gherkin, verify commands, results, status), DoR dependency row, DoD rows and merge sentence, issue register, assumption register, delivery-contract compliance, Phase-G finding PG-3, project brief, evidence output, closure, closure review | "#962 is open / to create / until they land / not met" | "#962 landed at `8588c1edf` (PR #978; 6 passed / 0 failed at `28889b9ed`); the remaining blocker is #975/#976" |
| `tr10/cadence_tranche-10_pi_meta.json` O2 | "green once the three code units (#962, #975, #976) land" | "green once #975 and #976 land (#962 landed at `8588c1edf`)" |
| `tr10/document_pi-plan_tranche-10.json` O2, O4, Plan, Evidence | the three-unit land/exit sentences | #975/#976, with #962 landed |
| `tr10/document_pi-objectives_tranche-10.json` O2, O4, Measurement, Evidence | the three-unit land/exit sentences | #975/#976, with #962 landed |
| `tr10/cadence_tranche-10_refinement_meta.json` re-estimate | the pin's roster with "now carried by #962, #975 and #976" | the same pin count, with "`v1-p93-1` landed at `8588c1edf`" |
| `pi-plan.json`, `pi-objectives.json` (authored bodies) | the round-3 text | the corrected inputs, byte-equal (verified) |
| `refinement-wsjf.json` (authored body) | the S12 re-estimate kept "stay open until #965 lands and the closure review is authored" | the input's "clear when the factory declares and publishes this pack's closure review (steps 3 and 8) and decides the closure gate (step 11)"; `why` and both re-estimates now equal the input's (verified) |
| issue #964 | "#755/#962/#975/#976 open"; the P3/P4 rows and requirement text | "#962 closed (PR #978); #975/#976 open"; the remaining two named |

The `cadences.json` readback is **not** edited: it is the dated 16:09 record of what the record
held before rounds 2–4. Its "three CODE packages (#962)" text is history, and this table is the
old → new.

Measured at the fourth round's head: both content checks exit 0 with `--closes true`; the previews
reproduce S12 12 failures and T5 11 (`T5-closure-outputs` passing) — the same lists as the third
round, `closed-on-red` included — because the record and the manifest are untouched; the batch dry
run refuses with exactly `tranche 10 is 'planned'; only authorised/closed/in_review may be
reworked`; the exit gate refuses with both receipts stale at `37f99108` against the `5389ef2b6`
pin; board.py `--dor` and `--contract` 0/0; `build-docs --check` 567/0; `check-docs` 12;
`check-data` 48; `promote-record --check` 524; `git diff --check` clean.
