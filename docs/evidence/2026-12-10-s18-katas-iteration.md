# S18 — the katas-tenant iteration and the corrected closure record (2026-12-10)

Unit: #2069. Revision: the deployed `CONVEYOR_GIT_SHA` at run time (recorded below).

## Why this unit exists

The 2026-12-08 closure of S18 certified "Met live" for an acceptance it had never run. The unit
re-runs the acceptance the project declares (`acceptance/programme/S18.toml`): one real
katas-tenant iteration — a candidate `capability_agent` version, one run, a comparison against a
promoted baseline, a recorded keep/revert, with screen 14 showing the same numbers.

Measured on 2026-12-10:

- The `kata` tenant had **no active V2 job binding** and no coach/kata job, so `kata.open` could
  not have run there at all. The "Met live" row cited a benchmark run in the work tenant with no
  kata action sequence and no screen numbers.
- The 2026-12-04 Phase-G row on the live contract `01a23d03…` is `01a2420e…`, whose own evidence
  records `source_review_id: 01a22b26…` — a **re-record** of the 2026-11-30 verdict, not a fresh
  review of the new contract.
- The seed and the live project row both read `closed`; the closure's "seed still active" open
  item was already stale when it was written.
- The live rework register carries **zero open S18 packages**: the two S18 cards
  (`closed_without_closure_review:S18`, `std-togaf-architecture-artifact-s18:S18`) are in a `done`
  lane, which the close gate's predicate excludes. Read at the close gate's own predicate
  (`card ⋈ list`, `meta.rework_key IS NOT NULL`, `meta.owner_project = 'S18'`).

## The tenant, provisioned through the public actions

| Act | Row |
|---|---|
| `industries.create software` | `01a2613f-515a-7b86-abbe-e2395f508811` |
| `departments.create improvement` | `01a2613f-6837-7174-850a-8e79b2da5c6e` |
| `job_catalogue.create kanban_coach` + activation | job `01a2613f-7f87-77c6-be18-dc64914777ca`; gate `01a2613f-9cda-7875-903d-d6881d937ebc` (human) |
| `job_catalogue.create kata_facilitator` + activation | job `01a2613f-870a-7fc0-8716-bb5b641e3b9d`; gate `01a2613f-a419-7a63-80f3-1fd282a4df89` (human) |
| `job_releases.publish` ×2 | `01a26140-92b1-798a-bab7-6d2ce1b85840`, `01a26140-9d76-7037-bab0-f88737ae38bd` |
| `job_bindings.create` coach / kata + activation | `01a26141-2d90-7d9e-944a-1574146653b3` (`meta_role=coach`, active), `01a26140-e6a0-7bf7-8c25-04939e225146` (`meta_role=kata`, active); gates `01a26141-2d93-7cb6-aa8c-407786f85089`, `01a26140-e6d5-77c2-91e2-81b6de92fc7c` (human) |

Both activation and binding gates were decided by `conveyor-approver`, the designated human
approver, through the HTTP route (`X-Active-Tenant: kata`); the admin service actor is refused a
human-only gate and was not used to fake one.

## The instrument

- Kata: `01a26203-12e3-7c9e-b183-8f215ecde02b` — benchmark instrument on suite
  `01a232e3-e27a-7aee-9095-4c59d28cf448` (`verified50-v1`, 50 instances, seed `27421012…`),
  threshold 0.05, pre-registered prediction: a convergence instruction that asks for the best
  patch after at most six tool calls reduces `no_attempt` and raises the resolved rate at the
  served 20-turn cap.
- Agent: `01a26142-3a0d-760f-93a4-faf3bad8f2d6` (`s18-kata-baseline`); version 3 = 20 turns
  (baseline), version 4 = the same 20 turns plus the convergence role text (candidate).
- The turn-budget lever at 32 is separately blocked: #2042 is merged (`dbd4344f`), but
  `:latest` cannot publish because main's design-pack check is red (`M2: no recorded UML/BPMN
  determination`), owned by #2190 / PR #2198. The pipeline fix itself is #2193 / PR #2196, also
  queued behind that red. The served cap is 20; the acceptance iteration runs within it, and the
  32 measurement is recorded as blocked by a named estate red, not deferred by S18.
- Two lower-turn attempts stay recorded: the #2042 lane's 12-turn run (`01a260f2…`) finished
  `succeeded` with all 50 withheld, and a 12-turn attempt here was cancelled on the same pattern.
  A sub-20-turn baseline grades nothing and cannot be a McNemar control.

### Runs

Two baselines were cancelled deliberately rather than allowed to span a revision change: a
12-turn attempt (`01a261bc…`) after the other 12-turn run proved a sub-20 baseline grades 0/50,
and a 20-turn attempt (`01a261be…`) because the image pipeline repair below would have deployed a
new revision before its candidate ran. The pair below is to run entirely at the revision the repaired
pipeline publishes (pending).

| Run | Id | Agent version | Status | Counts |
|---|---|---|---|---|
| baseline (20 turns, promoted) | `01a26287-33a4-7473-b021-8e34ff4aa558` | 3 | succeeded | 31 resolved / 0 unresolved; 19 withheld |
| candidate (20 turns + convergence) | `01a262d7-0c93-7637-9440-1259ef46921e` | 4 | succeeded | 30 resolved / 0 unresolved; 20 withheld |
| 12-turn attempts (invalid control) | `01a260f2-7227-76ff-8826-bbda7fb182d9` (succeeded, 50 withheld), `01a261bc-1354-7481-b506-cd3f383da7f5` (cancelled) | 2 | — | 0 graded |
| 20-turn attempt at the pre-fix revision | `01a261be-45a8-7afe-90cd-198c3dab1fab` (cancelled) | 3 | — | — |
| 20-turn attempt (driver stalled, 0 graded) | `01a261fe-6a04-7f7e-9772-14cf1331cb1a` | 3 | failed `driver_stalled` | 36 withheld, 14 pending, 0 graded |
| 20→32 kata (blocked by the main red) | closed inconclusive `01a261bd…` | — | — | — |

### The instrument fault (measured 2026-12-11T00:5xZ)

The first 20-turn baseline failed `driver_stalled` with **0 graded** and 36 withheld. Root cause
measured on the model host, not in the benchmark: the `local-llm` vllm on pgx listened but did not
answer (`/v1/models` timed out; the liveness probe's 1-token chat passed within its 60 s bound, so
the watchdog never self-healed). The managed `vllm.service` was restarted; the pair re-runs when it
serves. This is the same reason the #2042 lane's 12-turn run graded 0/50 — the instrument, not the
turn ceiling, was failing.

### The suite's placeholder registry (found + repaired 2026-12-11T00:4xZ)

After the engine restart, the one-case probe still withheld: its session pod never started, and
the events showed `Failed to pull image "registry.example.com:5000/swebench/…": lookup
registry.example.com: no such host`. The embedded seed (`seed/benchmark/verified50-v1.json`) writes
the **placeholder** host into every instance; the work tenant's working suite carries
`registry.internal:5000` with the identical repositories and digests (read from the primary). The
kata tenant's suite had been seeded from the placeholder document, so no session could ever pull.
Repair: the 50 `benchmark_instance.image` rows of suite `01a232e3…` in tenant `kata` had the host
rewritten `registry.example.com:5000` → `registry.internal:5000` (digests and repositories
unchanged; 50 rows; verified 50/50). The seed's placeholder host is a code defect recorded for a
follow-up unit.

### The missing inference entitlement (measured 2026-12-11T00:30Z)

With the image host repaired, the one-case probe pulled the image (37.7 s, 1.15 GB) and its session
started — then the producer recorded `no_attempt` with the note
`action-external-refused: inference refused the call with 401 (entitlement)`. The model is healthy
(a 0.3 s completion as the probe user); the kata tenant lacks the **inference-router** licence the
router requires (it accepts only a 43-character licence token whose app is `inference-router`). The
owner-approved chain that registers the tenant in the licences service, ensures the
`inference-router` bundle and mints the conveyor token is being applied; the probe re-runs after it.
This is the third estate fault the earlier closure never touched: a kata tenant had never been
given an inference licence because a kata had never run there. The owner-approved chain was
applied: the licences tenant already shared UUID `01a226dd…` (name `kata-conveyor`), the
`inference-router` bundle was ensured (`decision:"insert"`, licence
`23c29786-60a6-45ed-889f-fb2d1d5c7a52`, plan `standard`), and the conductor minted a sealed
`inference.token` (expires 2026-12-11T01:33Z; the `upstream_token.refresh` job re-mints).

### The deploy path

`ghcr.io/nonagenticai/conveyor:latest` had not published since 17:11Z, so #2042's 32-turn cap
could not deploy. The break was measured (run 48628741502: `E: Unable to locate package pandoc`)
and the fix is #2193 / PR #2196 (CI pending at this draft's time): all three design-pack install
sites pin pandoc 3.7.0.2 from its release tarball. Only after that PR passes and the main push
publishes does Flux roll the revision carrying #2042; the pair starts on that revision with the
image policy suspended for the runs.

### The comparison and the verdict

`benchmark_runs.compare` (a = candidate, b = promoted baseline): comparable `true`, both `23`,
neither `0`, a_only `0`, b_only `0`, discordant `0`, **p = 1.0**, missing_in_one `15`. The
improvement job recorded **`inconclusive`** on the candidate (`p = 1.0000 is not below 0.05`).

The finding is exact and not flattering: the convergence prompt did not change the paired result
(every case both runs graded, 23, resolved in both), and it did not improve coverage (20 withheld
against the baseline's 19). The turn/coverage lever the earlier closure blamed for its 34
withheld cases is **invisible to the contract's both-graded McNemar** — a candidate that grades more
cases gains `missing_in_one`, which the verdict excludes. The acceptance gate's "recorded
keep/revert" is therefore **not met** by this iteration; the loop itself is delivered and recorded.

### The screen

Live `/evals/improvement` in tenant `kata` (screenshot `/tmp/s14-kata-final.png`, captured
2026-12-11T03:3xZ under the browser lease, deployed `c9c01c03`): Baseline tile `01a26287`, Points
6, Comparable 5/6, Regressions 0. The baseline row is `31/31 · 100%` ("this is the baseline");
the candidate row `01a262d7` is `30/30 · 100%`, verdict pill **INCONCLUSIVE**, `a-only 0 · b-only
0 · p 1.000` (tooltip "p = 1.0000 not below 0.05"). The screen agrees with `benchmark_runs.get`
and `compare`.

## The corrected record

RUN_PENDING — the reopened and re-closed S18, its published corrected closure review, and the
verify-project result.
