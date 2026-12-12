# S18 live iteration — the all-cases verdict (2026-12-12)

Issue #2069 · the metric half #2274 merged as `609e2261e5dbe917ba69560e816ed97be8aa7e13`
(PR #2301) · pre-registered kata `01a264b9-c337-7cd0-b1c5-3df12558a6fc` · tenant `kata`.

Status: **the iteration ran end to end; the recorded verdict is `inconclusive`** (all-cases exact
McNemar p = 0.1435). The pre-registered prediction is falsified. Nothing below is projected or
inferred: every value is a read-back from the live record at the ids it names.

## The deployed revision

| item | value |
|---|---|
| metric build (serves `verdict_metric` on `benchmark_runs.start`) | `609e2261`, `CONVEYOR_BUILD_TIME=2026-12-12T01:14:14Z` |
| mid-pair roll | `f0f1bffb` (`2026-12-12T01:59:40Z`, a walk/game PR #2330) |
| producer-path diff `609e2261..f0f1bffb` | **empty** over `crates/actions/src/benchmark`, `crates/actions/src/executor`, `crates/domain/src/benchmark`, `crates/store/src/benchmark.rs`, `apps/server/src/benchmark_producer.rs`, `apps/server/src/benchmark_improvement.rs` |
| build after the last run | still `f0f1bffb` |

The pair observes one producer: the only roll inside the window changed no producer file.

## The probe — the lever reaches the producer

| run | label | options | result |
|---|---|---|---|
| `01a267c7-71b2-7ba5-819d-f8d859f8d66f` | `conveyor-s18-probe-final+failing-test` | 1 case `django__django-11451`, agent v5 @ 32 turns, `max_tool_calls 50`, concurrency 1 | `succeeded`; resolved **1/1**; no tool limit, no infra error |

## The fresh baseline

| item | value |
|---|---|
| run | `01a267e2-5377-756e-bb33-c2582f2d60f2` |
| label | `conveyor-s18-kata-final+failing-test` |
| agent snapshot | `s18-kata-baseline` **v6**, `max_iterations 20`, `local-llm`, `agent@1`, timeout 1200 |
| run options | `concurrency 6`, `with_failing_test true`, no tool-budget override (producer default 24) |
| window | `2026-12-12T01:33:41Z` → `02:21:25Z` |
| counts | resolved **25**, unresolved 1, withheld **24** (`no_attempt`); graded 26 (25/26) |
| promoted | the suite's `baseline_run_id` became this run at `02:22:06Z` |

## The candidate

| item | value |
|---|---|
| run | `01a2680f-0c03-701a-ba70-8e78a189051f` |
| label | `conveyor-s18-kata32-final+failing-test` |
| agent snapshot | `s18-kata-baseline` **v7**, `max_iterations 32` |
| run options | `max_tool_calls 50`, **`verdict_metric all_cases`**, `concurrency 6`, `baseline_run_id` = the run above |
| window | `2026-12-12T02:22:35Z` → `03:21:33Z` |
| counts | resolved **32**, unresolved 1, withheld **17** (`no_attempt`); graded 33 (32/33) |

## The comparison (`benchmark_runs.compare`, a = candidate, b = baseline)

| view | both | neither | a_only | b_only | cases | p |
|---|---|---|---|---|---|---|
| graded (default) | 20 | 1 | 0 | 0 | 21 | 1.0000 |
| all_cases | 20 | 13 | **12** | **5** | 50 (excluded 0) | **0.143463134765625** |

Recorded verdict on the candidate: **`inconclusive`**, with the note verbatim:

> all_cases p = 0.1435 is not below 0.05: the candidate has not moved the result (graded p = 1.0000)

## The pre-registered prediction and its outcome

The kata's hypothesis: *"resolves at least six more of the 50 ... with no candidate-only loss, so
the exact McNemar over all 50 ... gives p < 0.05 and the job records keep. Falsified by fewer than
six more resolved cases or p >= 0.05."*

Observed: **+7 net** (32 vs 25), but with **5 candidate-only losses** (12 gained, 5 lost). The exact
McNemar on (12, 5) is **p = 0.1435** — not significant. **The prediction is falsified**; the
recorded verdict is correctly `inconclusive`, not `keep`.

The graded view cannot see this at all (0 discordant on the intersection), which is exactly why the
declared all-cases metric exists: it saw the movement (net +7) and it also saw the losses.

## The kata record

| item | value |
|---|---|
| kata | `01a264b9-c337-7cd0-b1c5-3df12558a6fc` — `measured` at v6, `closed` at v7 |
| measurement | `01a26846-d040-761d-8e37-22468b229919`; `metric_key = resolved_rate_all_cases` |
| scores | candidate **0.64** (32/50), baseline **0.50** (25/50), delta **+0.14** |
| verdict in the measurement | `inconclusive` (both views carried in `comparison`) |
| close | outcome **`inconclusive`** with the measured reason; not adopted |

## The screen (S18U2.4)

`/evals/improvement` in the `kata` tenant ("Kata improvement loop · kata"), signed in as the
designated approver through Keycloak; 0 page errors. The rendered screen shows:

- BASELINE card: `01a267e2` — "the suite's promoted run";
- the candidate row `01a2680f` (capability_agent v7): resolved **32/33**, rate **97%**, pill
  **INCONCLUSIVE**, VS BASELINE **all-cases 32/50 vs 25/50 · a-only 12 · b-only 5 · p 0.143**,
  delta **CANDIDATE BETTER**;
- the baseline row `01a267e2` (v6): 25/26, 96%, "this is the baseline".

These equal `benchmark_runs.get` (`n_resolved 32`) and `benchmark_runs.compare` (`a_only 12`,
`b_only 5`, `p 0.1435`). The p renders as `0.143`, never `0.000`. Screenshot:
`docs/evidence/2026-12-12-s18-improvement-screen.png`.

## The gate sentence, assessed clause by clause

`acceptance/programme/S18.toml`:

> one real katas-tenant iteration: a candidate `capability_agent` version, one run, a comparison
> against the promoted baseline under a metric declared on the run before it starts (`graded` or
> `all_cases`), and a recorded keep/revert — with the screen showing the same numbers.

| clause | state |
|---|---|
| one real katas-tenant iteration, a candidate version, one run | met — `01a2680f`, v7, 50 cases |
| a comparison against the promoted baseline | met — baseline `01a267e2`, promoted before the candidate started |
| under a metric declared before the run | met — `verdict_metric: all_cases` recorded in the start's options; the server refused the pre-fix grade-and-hope path |
| a recorded keep/revert | **not met by this candidate** — the honest recorded verdict is `inconclusive` (p = 0.1435). The loop's earlier live `keep` (`01a253f0`, p = 0.0020, 2026-12-08) remains on record, but it is a different comparison |
| the screen shows the same numbers | met — the screen check above |

## Commands

All acts used the deployed pod's admin CLI, `conveyor admin action invoke --tenant kata --name
<action> --input /dev/stdin` with `{"input": {...}}` on stdin:

- `benchmark_runs.start` ×3 (probe, baseline, candidate) — the options above are the recorded ones;
- `benchmark_runs.promote {"id": "01a267e2-..."}`;
- `benchmark_runs.compare {"a_run_id": "01a2680f-...", "b_run_id": "01a267e2-..."}`;
- `kata.measure {"kata_id": "01a264b9-...", "candidate_run_id": "01a2680f-...", "baseline_run_id": "01a267e2-..."}`;
- `kata.close {"kata_id": "01a264b9-...", "outcome": "inconclusive", "reason": "..."}`;
- `capability_agents.update {"agent_id": "01a26142-...", "max_iterations": 20|32, "_version": 5|6}`;
- the screen: a leased Playwright run as `conveyor-approver` against `https://conveyor.nonagentic.ai`.
