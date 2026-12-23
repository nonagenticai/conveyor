# CI cost — nextest test-step timings and the #20 completion record

Durable completion evidence for the closed CI-cost issue **#20** ("CI cost: caller switches to
nextest over a shared per-job Postgres"), recorded by closure follow-up **#3362**. Every value
below is quoted from the closed #20 issue record (`nonagenticai/conveyor` issue #20 body and
comments annotated `re-created from the private repo`); nothing is inferred from the replacement
caller.

## First measured run — timeout values (unchanged)

The first measured run kept the caller's timeouts unchanged. The values are recovered from the
#20 issue record, Definition of done:

> - [ ] Timeouts unchanged for the first measured run (`test_timeout_minutes: 55`, `checks_timeout_minutes: 70`); tightened only from the measurement.

| Setting | Value | Recovered from |
|---|---|---|
| `test_timeout_minutes` | 55 | #20 issue body, Definition of done line 70 |
| `checks_timeout_minutes` | 70 | #20 issue body, Definition of done line 70 |

The legacy `.github/workflows/ci.yml` does not exist in this repository at the issue baseline
`main@fcc615abf6591f9a8b242b48d4b94cf2a16abc4d` (`git cat-file -e` fails); it existed only in the
wiped private repository (referenced in #20 as blob `72bf2117cc`). The replacement public caller is
`.github/workflows/ci-public.yml`. Because the 55/70 values are recovered from the closed #20
issue record, no owner-recorded amendment is needed for this record.

## Measured test-step timings (before/after)

| Measurement | Run | Head / merge | Result | Source |
|---|---|---|---|---|
| Baseline, docs-only | `42976528048` | — | job 31m5s; test step **25.4 min** | #20 Baseline and comments |
| Post-change, green | `42998918171` | `babc0af`; PR #34 merged as `e976cedd` | test step **22m27s** (nextest execution 14m51s + compilation) against the 25.4-min baseline; nextest `Summary [890.507s] 1229 tests run: 1229 passed (1 slow), 5 skipped`; doctests for `conveyor_server`, `conveyor_store`, `conveyor_web`, `conveyor_workflow`; `TEST_DATABASE_URL` from the archetype, no harness Postgres container | #20 completion comment (`<!-- completion -->`) |

Additional recovered run records from #20 (not the acceptance pair):

| Run | Head | Recorded result |
|---|---|---|
| `42989609916` | `0213f8d` | test step 10m37s, aborted at 1047/1229 by shm failures; job total 19m26s |
| `42995623647` | `a377cf0` | 1049/1229 passed, 2 failed with `53100 could not resize shared memory segment … No space left on device` |
| `42985077337` | `a67f9be` | red: `XX000 tuple concurrently updated` at `a_bound_run_may_lower_a_cap` |
| `42986905237` | `dbe2ee8` | red: same `XX000` failure at `an_agent_node_runs_the_capped_loop_and_traces_every_call` |

## Provenance

- Source issue #20 (`closed`), body and comments (the completion comment is re-created from the
  private repository record). The timeout values are on the body's Definition of done line; the
  baseline and post-change timings are on the body Baseline/Current state and the completion
  comment.
- Legacy caller absent from this tree at the issue baseline; `.github/workflows/ci-public.yml` is
  the replacement public caller.
- Issue baseline: `main@fcc615abf6591f9a8b242b48d4b94cf2a16abc4d` (#3362).
