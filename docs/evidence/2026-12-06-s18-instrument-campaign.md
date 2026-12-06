# S18 live improvement verdict — the 2026-12-06 instrument campaign

Issue #1687 (#12's reopened acceptance: "a fresh live improvement run at a deployed revision carrying
#638, with a decisive verdict, recorded as evidence"). Measured 2026-12-06, 17:41–19:32Z, on the
deployed conveyor. **Outcome: no decisive verdict is attainable with the current instrument** — the
two defects below cap both candidate arms. The owner chose the instrument repair (executor tools)
over a waiver on 2026-12-06; this record is the measured basis for that repair.

## The suite and the baseline

- Suite `verified50-v1` (`01a1d039-0d04-7568-98ab-457e1d84fab0`), 50 SWE-bench-Verified instances.
- Baseline (direct arm) `01a23348-2362-7934-98c8-2f6effe96480`: 2026-12-01T20:25–23:14Z, `local-llm`,
  c=6, failing-test, n=50, **32 graded** (10 resolved / 1 unresolved / 21 apply_failed), 18 no_attempt.

## Candidate 1 — the capability arm (`01a24c72-4c5b-754a-87ba-93a581003b2d`)

- `capability_agent` `01a1d3e9-5ac3-7bac-90f6-d3fb266147f6` (v5: `local-llm`, 1200 s, 11 turns),
  deployed `CONVEYOR_GIT_SHA` `336d20e5`, started 17:41Z, finished 17:51Z.
- **3 graded, all apply_failed; 47 no_attempt** ("the agent produced no patch"); resolved 0.
- Improvement job: **inconclusive**, p = 1.0000 (the 47 unmeasured cases are `missing_in_one`, not
  losses — McNemar's paired denominator is 3).

**Cause, read from `apps/server/src/benchmark_producer.rs`:** the `conveyor` arm's request is
deliberately tool-less (`tools` omitted; vLLM rejects `tools: []`) and carries **no source
context** — only the problem statement. The direct arm gets `source_context(&instance)` (up to 8
oracle files, 64 KiB) and the failing-test prompt. With no repository material the model produces
a patch only when it has memorised the fix (the three django instances); across 50 mixed repos that
is 3/50.

## Candidate 2 — the process arm (`01a24c7d-…` probe, then `01a24cd5-36a4-7a84-a63e-83c40442927f`)

The published `swebench-fix` process (`01a249cc-8530-7bf3-b288-28cba1d991dd`, seeded 2026-12-06
05:20Z) runs one `agent.run` step (`function: fix`) whose answer is the patch.

- Pre-fix probe (3 cases, deployed `336d20e5`): 3/3 `no_attempt`, `runs.list` →
  `process_step_failed: tool_budget_exceeded: run … has no spend budget`. The producer started
  `process_runs.start` with `inputs: {}`; the spend gate (D45) refuses an unbudgeted model-calling
  run before any call. **Fixed as #1695 / PR #1696** (`inputs.limits.cost_budget_usd` = 5.0),
  merged `8632a1fc`, deployed 19:27Z, and the budget refusal no longer appears.
- Post-fix probe (3 cases, deployed `8632a1fc`): 3/3 `no_attempt`, `runs.list` →
  `process_step_failed: action-external-refused: inference refused the call with 404`. The
  inference router's catalogue (`gitops-production` providers configmap) serves only `local-llm`
  (`pgx-local`, enabled) and `mlx-community/gpt-oss-20b-MXFP4-Q4` (`mini3-local`, enabled);
  `deepseek`, `xai`, `claude` and `mlx-local` are `enabled: false`, and `claude-sonnet-5-5` —
  the model every seeded process agent names (`seed/processes/named.yaml`) — is not in the
  catalogue. Router log: `requested_model=claude-sonnet-5-5 served_provider=None status=404`.

## Why the comparison could not decide (before the repair)

`benchmark_runs.compare` pairs only cases graded in **both** arms. The candidate's produce rate was
the binding constraint: 3/50 for the capability arm, 0/3 for the process arm (platform-blocked).
McNemar needs one direction of discordant pairs to reach p < 0.05 (six such pairs at minimum); a
paired denominator of at most 3 made `inconclusive` structural, exactly as the 2026-11-23 run
measured (p = 1.0).

## The source-parity run — the denominator is repaired, the verdict is not (2026-12-06)

#1700 / PR #1701 (merged `d8bb574bb`, deployed 21:03Z) gives the pipeline arm the direct arm's
`source_context`. The next capability-arm run — `01a24d2c-bc8e-7c3b-9d96-47f497b94576`, 21:05–21:52Z
on deployed `d8bb574bb`, 50 cases, agent v5, c=6 — measured:

| item | value |
|---|---|
| counts | **47 graded** (6 resolved, 6 unresolved, 35 apply_failed), 3 withheld |
| comparison with `01a23348` | `a_only 4`, `b_only 9`, `both 1`, `neither 17`, `missing_in_one 17`, `discordant 13` |
| verdict | **inconclusive**, p = 0.2668 |

The paired denominator is now 31 (vs 3): the instrument can reach significance when the pipeline
differs from the direct arm by enough. It does not yet: with source parity and no tools, the agent
resolves 6 of 50 against the baseline's 10, and 13 discordant pairs split 9–4 — p = 0.267. The
remaining lever is the loop's own capability: **executor tools** (file read/edit and the case's
test command inside the sandbox), the next increment of the repair the owner chose.

## What the repair must deliver

1. **Executor tools for the pipeline agent**: read a file, write/edit a file and run the case's
   tests inside the case's sandbox, bound and budgeted like any model call — the "executor-backed
   producer" S18's title promises. Today no file/exec/sandbox action exists in the registry, and
   the producer's agent request is tool-less by construction.
2. **Source parity while the tools are absent** — **delivered** (#1700 / PR #1701, deployed
   `d8bb574bb`): the pipeline arm carries the same `source_context` the direct arm gets; the
   paired denominator moved from 3 to 31 (see § The source-parity run).
3. Then re-run: one capability-arm candidate against `01a23348`, and when its yield reaches the
   paired denominator the McNemar rule needs, the improvement job records keep or revert.

## State at record time

- #1695 (#1696) merged and deployed: the process arm's spend budget is declared.
- #1687 and #12 stay open: P2 is `WAITING` on the repair above.
- #1521: the nine supersede entries and the #1659 adoption are committed on
  `issue/1521-proof-waivers`; a dry render shows 0 refusals after #12 clears, and the certificate
  waits on #12.
