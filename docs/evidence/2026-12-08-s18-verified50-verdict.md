# S18 live improvement verdict — the 2026-12-08 verified50 tools run

Issue #1687 (#12's reopened acceptance: "a fresh live improvement run at a deployed revision
carrying #638, with a decisive verdict, recorded as evidence"). **Status: decisive — `keep`**
(p = 0.0020, 10 candidate-only vs 0 baseline-only).

The machine receipt this record accompanies is
`docs/evidence/s18-live-verified50-2026-12-08.json`; `apps/server/tests/s18_live_receipt.rs` binds
`@verify=S18LIVE-P1.1` and `@verify=S18LIVE-P2.1` to it, so the values below and the receipt must
agree.

## The suite and the baseline

- Suite `verified50-v1` (`01a1d039-0d04-7568-98ab-457e1d84fab0`), 50 SWE-bench-Verified instances.
- Baseline run `01a23348-2362-7934-98c8-2f6effe96480`, the committed direct arm: label
  `baseline-verified50-2026-12-01+failing-test`, counts `resolved 10, unresolved 1,
  apply_failed 21, withheld 18`.

## The candidate run

`benchmark_runs.get` (`RunView`), a = the candidate, b = the baseline:

| item | value |
|---|---|
| run id | `01a253f0-1212-753b-93f2-4a0f48e6a19f` |
| label | `conveyor-verified50-tools-2026-12-08+failing-test` |
| status | `succeeded` |
| n_cases | 50 |
| counts | `resolved 15, unresolved 1, withheld 34` |
| improvement_verdict | `keep` |
| improvement_note | p = 0.0020 with a positive delta (10 candidate-only vs 0) |

The run's options pin the instrument: arm `conveyor`, agent snapshot v6 (`local-llm`, prompt
`agent@1`, the three `benchmark_sandbox.*` tools, `max_iterations: 20`, `timeout_secs: 1200`),
`concurrency: 6`, `with_failing_test: true`, `baseline_run_id` = the committed baseline.

## The deployed revision

| item | value |
|---|---|
| deployed `CONVEYOR_GIT_SHA` | `0e1f1d4c4f4d7020f0a5751dd729c36af34aee95` (read live from the serving pod after the mid-run roll — the revision the graded cases ran on) |
| deployed at (UTC) | the run SPANNED a worker roll: the pre-04:47Z image was the one promoted from the merge chain carrying #1803 (its cases exercised the repaired transport — the ledger records 186 `read_file` ok, 35 `edit_file` ok, 76 `run_tests` ok, zero errors, which no pre-repair image could produce); the pod restarted at 04:47Z applying migrations and from then ran `0e1f1d4c` |
| start / finish (UTC) | 2026-12-08T04:36:11Z / 2026-12-08T05:41:48Z |

## The counts

| verdict cell | count |
|---|---|
| resolved | 15 |
| unresolved | 1 |
| apply_failed | 0 |
| eval_timeout | 0 |
| infra_error | 0 |
| no_attempt | 34 |
| withheld (no_attempt + infra_error) | 34 |
| graded | 16 |

The withheld split, from the producer notes and the worker log: mostly `agent.turn_limit` (the
agent used its 20 of 20 turns without a usable patch — the sandbox tools were healthy in those
cases: run-wide the ledger records 186 `read_file` ok, 35 `edit_file` ok, 76 `run_tests` ok and
zero errors); one case's session pod did not start within 300 s (concurrency-6 capacity); four
notes were lost when the worker pod restarted mid-run (migrations at 04:47Z). Per-case tool
attribution is not recorded in the ledger (`trace_id` is run-scoped); per-case transcripts exist as
`document` rows titled `benchmark log <instance_id>`.

## The comparison (`benchmark_runs.compare`)

a = the candidate run, b = the baseline `01a23348`:

| `CompareView` field | value |
|---|---|
| comparable | `true` |
| reason (when not comparable) | — |
| both | 3 |
| neither | 1 |
| a_only | 10 |
| b_only | 0 |
| discordant | 10 |
| p_value | 0.001953125 |
| missing_in_one | 20 |

## The verdict

| item | value |
|---|---|
| improvement_verdict (`keep` / `revert` / `inconclusive`) | `keep` |
| improvement_note | p = 0.0020 with a positive delta (10 candidate-only vs 0) |
| deciding p_value (< 0.05 required) | 0.001953125 |

The decisive pairing is CONTRACT §19's both-graded one (a_only 10, b_only 0). A sensitivity view over
the full 50-case pairing (counting a `no_attempt` as not resolved on both sides) yields 12 candidate
resolutions vs 7 baseline resolutions, sign-test p ≈ 0.36 — the same direction, not significant.
The recorded verdict uses the contract's method; `missing_in_one: 20` is reported beside it so the
direction is not hidden.

## Per-instance verdicts

Candidate = `produce_status/verdict`; baseline likewise. `no_attempt/pending` is the withheld cell.

| instance | candidate verdict | baseline verdict |
|---|---|---|
| astropy__astropy-13033 | ok/resolved | ok/apply_failed |
| astropy__astropy-14539 | no_attempt/pending | no_attempt/pending |
| django__django-10880 | no_attempt/pending | ok/apply_failed |
| django__django-11149 | no_attempt/pending | ok/apply_failed |
| django__django-11163 | ok/resolved | ok/apply_failed |
| django__django-11451 | ok/resolved | ok/apply_failed |
| django__django-11490 | no_attempt/pending | no_attempt/pending |
| django__django-11848 | ok/unresolved | ok/unresolved |
| django__django-11880 | ok/resolved | ok/apply_failed |
| django__django-13112 | no_attempt/pending | no_attempt/pending |
| django__django-13158 | no_attempt/pending | no_attempt/pending |
| django__django-13401 | no_attempt/pending | ok/apply_failed |
| django__django-13512 | ok/resolved | ok/apply_failed |
| django__django-14500 | ok/resolved | no_attempt/pending |
| django__django-14672 | ok/resolved | ok/apply_failed |
| django__django-15104 | ok/resolved | ok/apply_failed |
| django__django-15278 | ok/resolved | ok/resolved |
| django__django-16082 | ok/resolved | ok/resolved |
| django__django-16256 | no_attempt/pending | no_attempt/pending |
| django__django-16333 | ok/resolved | ok/apply_failed |
| django__django-16493 | ok/resolved | ok/resolved |
| django__django-16527 | ok/resolved | ok/apply_failed |
| django__django-16950 | no_attempt/pending | no_attempt/pending |
| django__django-17029 | ok/resolved | ok/apply_failed |
| matplotlib__matplotlib-23412 | no_attempt/pending | ok/apply_failed |
| matplotlib__matplotlib-23476 | no_attempt/pending | no_attempt/pending |
| matplotlib__matplotlib-24627 | no_attempt/pending | no_attempt/pending |
| mwaskom__seaborn-3069 | no_attempt/pending | no_attempt/pending |
| pallets__flask-5014 | no_attempt/pending | ok/apply_failed |
| psf__requests-6028 | no_attempt/pending | no_attempt/pending |
| pydata__xarray-3095 | no_attempt/pending | no_attempt/pending |
| pydata__xarray-6461 | no_attempt/pending | ok/apply_failed |
| pylint-dev__pylint-7277 | no_attempt/pending | ok/resolved |
| pytest-dev__pytest-5787 | no_attempt/pending | no_attempt/pending |
| pytest-dev__pytest-7982 | no_attempt/pending | ok/apply_failed |
| scikit-learn__scikit-learn-10844 | no_attempt/pending | ok/resolved |
| scikit-learn__scikit-learn-25232 | ok/resolved | no_attempt/pending |
| scikit-learn__scikit-learn-25747 | no_attempt/pending | no_attempt/pending |
| sphinx-doc__sphinx-10449 | no_attempt/pending | ok/resolved |
| sphinx-doc__sphinx-7985 | no_attempt/pending | no_attempt/pending |
| sphinx-doc__sphinx-8475 | no_attempt/pending | ok/apply_failed |
| sphinx-doc__sphinx-9258 | no_attempt/pending | ok/apply_failed |
| sympy__sympy-12096 | no_attempt/pending | ok/resolved |
| sympy__sympy-13480 | no_attempt/pending | ok/resolved |
| sympy__sympy-21847 | no_attempt/pending | ok/resolved |
| sympy__sympy-22456 | no_attempt/pending | no_attempt/pending |
| sympy__sympy-23413 | no_attempt/pending | no_attempt/pending |
| sympy__sympy-23950 | no_attempt/pending | ok/apply_failed |
| sympy__sympy-24213 | no_attempt/pending | ok/resolved |
| sympy__sympy-24443 | no_attempt/pending | ok/apply_failed |

## State at record time

- #1803 (the exec transport: the RBAC `get` verb, the v5 stream marker, the argv edit) is MERGED
  (`032b07815`) and closed; its gitops half is merged (Role verbs `["create","get"]`); the
  one-case probe `01a253ed-7099` resolved with the three tools recorded `ok`.
- #12's reopened acceptance is met by this record: a fresh live improvement run at a deployed
  revision carrying the pipeline, with a decisive verdict.
- Follow-ups this run raised, not this unit: `agent.turn_limit` is the dominant withheld mode — the
  next lever is the agent's iteration/tool-call budget or its convergence prompt; one session-pod
  start timeout at concurrency 6 (capacity); producer notes are pod-log-only (observability);
  `edit_file` requests over the runtime's ~128 KiB argv limit fail opaquely (a size cap is owed).
- #1521 (the proof-of-delivery certificate) unblocks once #12 closes on this evidence.
