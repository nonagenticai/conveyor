# S17 core — measured evidence (steps 1–7)

Session `s17-benchmark-core`, 2026-11-09. Docs were already landed by `movies-01`; this lane built the
pure measurement core and proved it against the frozen 2026-09-17 artefacts. Nothing here needs a cluster.

## What was built

| file | what |
|---|---|
| `crates/domain/src/benchmark/{mod,arm,mcnemar,specgen,parsers,grade}.rs` | arm identity, exact McNemar, the swebench 5.0.2 eval-script transform, 6 parser functions covering all 12 repos, the verdict ladder |
| `crates/domain/tests/benchmark_specgen.rs` + `tests/fixtures/benchmark/golden-eval-scripts.json` | 50 golden eval scripts produced once by `swebench==5.0.2` |
| `tools/seed-benchmark/` (standalone crate, not a workspace member) | reads the pinned parquet, writes the hashed seed artifact |
| `seed/benchmark/verified50-v1.json` + `seed/benchmark/images-verified50-v1.lock.json` | the seed and its image lock |
| `migrations/0025_s17_benchmark.sql` | the four tables of DATA-ARCH §2.18 + RLS |
| `crates/actions/tests/benchmark_parity.rs` + `tests/fixtures/benchmark/2026-09-17/` | the 17 frozen runs (557 rows) and the parity gate |
| ledger lists | `crates/store/src/migrate.rs`, `crates/store/tests/s07_schema.rs` (both end at 25) |

## The eval-script oracle (one-time, development only)

swebench 5.0.2's `make_test_spec` does **not** build the script from a spec table: it takes the dataset's
`eval_script`, strips `#!/bin/bash`/`set -uxo pipefail`, inserts

```
SWEBENCH_TEST_EXIT_CODE=$?
: '>>>>> End Test Output'
echo ">>>>> Test Exit Code: $SWEBENCH_TEST_EXIT_CODE"
```

and re-adds the header (`swebench/harness/utils.py:215-245`, `types.py:44-49`). The golden fixture was produced
with the old repo's own pinned environment, run once and never in the build or the image:

```bash
cd ~/Movies/conveyor-bench
UV_PROJECT_ENVIRONMENT=/tmp/s17-oracle-venv uv sync --frozen
/tmp/s17-oracle-venv/bin/python - <<'EOF'
import json, pyarrow.parquet as pq
from swebench.harness.utils import make_test_spec
ids = json.load(open('data/verified50-v1.json'))
rows = {r['instance_id']: r for r in pq.read_table('/tmp/s17-oracle/verified-78f471bf.parquet').to_pylist()
        if r['instance_id'] in set(ids)}
json.dump([{'instance_id': i, 'eval_script': make_test_spec(rows[i]).eval_script,
            'dataset_eval_script': rows[i]['eval_script'], 'log_parser': rows[i]['log_parser'], ...}
           for i in ids], open('/tmp/s17-oracle/golden-eval-scripts.json', 'w'))
EOF
```

Dataset pinned at `SWE-bench/SWE-bench_Verified` @ `78f471bf655a3137b2e8a75af1501690ec009ec3`
(parquet sha256 `030cfd7f2a704c4c0226e7f104c725a3b41230b1d3517f9c915ad7ea5be3fa25`, 6,304,616 bytes).

## Measured

| claim | measurement |
|---|---|
| Golden eval scripts | **50/50 byte-identical** (`cargo test -p conveyor-domain --test benchmark_specgen`) |
| Seed artifact | 50 instances, 760,354 bytes, `seed_sha256 27421012ad8bbd712228c8a0be14a02bf82093d8777cf88a1c72b7ec2118ea0a`, `image_lock_sha256 ed5d1fabc5b835012a4969a7e4df7a1bbd947860dbb3aa99e6ab0ca89e8cb8f6` |
| Seed determinism | regenerated to `/tmp` and `cmp`-identical to the committed file |
| Parity | **555/555 graded rows** across 17 banked runs, every row's `status`, `resolved`, four `tests_status` lists and `infra_failure` equal to `results.jsonl` |
| Ungraded rows | 2 rows (k8s API timeouts, `report` absent, empty log) — the sandbox driver's `infra_error`, outside the grader's set by construction |
| Gold controls | `091615504508` 50/50, `091709203869` 50/50 |
| Empty controls | `09161555116e` 0/50, `0917093013f5` 0/50 |
| Early gold runs | `09161231d54b` 0/2 and `091612332af6` 0/50 — historical pre-fix runs, **reproduced**, not controls |
| McNemar pair | `09180535e0cc` (conveyor-oracle-files+failing-test, 24) × `091719199e42` (qwen-oneshot-oracle-files+failing-test, 28) = both 22 · neither 20 · a-only 2 · b-only 6 · discordant 8 · **p = 0.289** |
| Refusal | `09171352d352` (oracle `files`) × `091719199e42` (`files+test`) = `comparable:false` |
| Unit vectors | `p = 0.180` (21/20/2/7 ⇒ 9 discordant) and `p = 0.289` (22/20/2/6 ⇒ 8) |
| Migration | `_sqlx_migrations` row 25 `s17 benchmark` success; the four tables `relrowsecurity AND relforcerowsecurity` = `t` (compose `conveyor_dev`, the dev box) |

## Gate — run on the build host through `rbuild` (CONTRACT §16; the dev box refuses local cargo)

| step | result |
|---|---|
| `rbuild -- test --workspace --locked` | **615 passed · 0 failed · 3 ignored across 116 test binaries** (detached run, exit 0); the only later source change was improve-01's whitespace-only `jwks.rs` reformat, after which `-p conveyor-auth` was re-run green |
| `rbuild -- clippy --workspace --all-targets -- -D warnings` | clean |
| `rbuild -- test -p conveyor-domain --test benchmark_specgen` | 3/3 (golden 50/50) |
| `rbuild -- test -p conveyor-actions --test benchmark_parity -- --nocapture` | 2/2 (555/555 rows) |
| `rbuild -- run -q -p conveyor-server -- --print-openapi --check-lock` | 210 ops, unchanged |
| seed tool on the build host (clippy, fmt, run + `cmp`) | clean; regenerated artifact byte-identical to the committed one |
| `rbuild -- fmt --all -- --check` | **green (exit 0, no diff)** after improve-01 reformatted `crates/auth/src/jwks.rs` (whitespace-only, its file); `-p conveyor-auth` re-ran green afterwards (37 tests) |
| RLS + ledger (local psql, compose `conveyor_dev`) | four tables `t`/`t`; migration 25 success |

⚠️ The `psql` probes observe the dev box's compose database, **not** the the build host throwaway test cluster the `test`
commands run against; the slice's gate block now says so explicitly. `benchmark_rls` (steps 8–12) will make
the app-level assertion a Rust test.

## Mutation checks (a test must be able to fail)

| mutation | expected | observed |
|---|---|---|
| `parse_log_pytest`: key `parts[1]` → `parts[0]` (also hits matplotlib) | parity red | **red — 2 failures**, restored (cmp-identical) |
| McNemar tail `0..=k` → `0..k` | both p-vectors red | **red — 3 failures**, restored |
| arm comparability also requires the pipeline | conveyor-vs-qwen pair refused | **red — 2 failures**, restored |
| the `APPLY_PATCH_FAIL` early return disabled | apply-failed ladder test red | **red — 2 failures**, restored |
| eval-script insertion index `i + 2` → `i + 1` | golden 50/50 red | **red — 2 failures**, restored |

Every new test was shown able to fail before the gate was taken green.

## Not in this lane

Steps 8–12: `store::benchmark`, the eight actions/scopes/registry counts, `apps/server/src/sandbox.rs`,
`benchmark.run.poll`/`benchmark.reap`, `--write-lock`. The `conveyor` arm and screen 14 are S18; screens are S12.

## Steps 8–12, session 2 (2026-11-09) — store, sandbox, driver built; action wiring held by peers

Landed and measured (all commands via `rbuild` on the build host):

| piece | proof |
|---|---|
| `store::benchmark` | `benchmark_rls` green: seed created → same `seed_sha256` a no-op → different hash `SeedConflict`; grader projection returns answers, producer projection does not; run counters derived from cases (2/2/1); a finalised case refuses a second write; an over-cap patch refuses before the CHECK; the paired map spans both runs; promote sets `baseline_run_id`; tenant B sees nothing and a forged `tenant_id` is `42501`; owner sees 0 on all four (FORCE), superuser sees 1/2/2/4 |
| `seed_benchmark` + `migrate --seed` | the artifact is embedded (same pattern as `seed/catalogue.json`) and the seed is idempotent per tenant |
| `apps/server/src/sandbox.rs` | fail-closed (`NotConfigured` without `SANDBOX_NAMESPACE`, `Credential` without a token); manifests carry `automountServiceAccountToken=false`, `enableServiceLinks=false`, the pull secret, the digest image, caps, the 1,000,000-byte ConfigMap cap and `POD_DEADLINE_S`; the node selector/toleration are env config (SPEC R12), never hardcoded; the runner script keeps swebench 5.0.2's four `GIT_APPLY_CMDS` in order (read from the pinned sdist, not memory) |
| `benchmark_worker::poll_with` | a stub Kubernetes API + the in-memory object store drive two ticks: tick 1 starts exactly 2 deterministic Jobs, tick 2 reads them Succeeded, grades both logs `unresolved`, stores 2 S09 documents, finishes the run with `control_ok = Some(false)` |
| clippy / fmt | `clippy -p conveyor-server -p conveyor-store --all-targets -D warnings` clean; fmt clean on every touched file |

Mutations (each restored afterwards): `automountServiceAccountToken=true` → manifest test red; gold
`control_ok = Some(true)` → driver test red; the seed-conflict comparison disabled → RLS test red. The
`job_name` test also caught a real collision — two UUIDv7 ids from the same millisecond share the leading
8 hex digits, so the name now uses 12 hex digits of SHA-256 over the full run id.

Deviations and gaps recorded:
- The sandbox client uses the workspace `reqwest` instead of `kube` + `k8s-openapi` (five REST calls; no new
  dependency tree in a lock three lanes share). The wire behaviour and the manifest contract are unchanged.
- ⛔ **The `baseline` arm's producer has no build step in S17 §6.** `baseline.py` (pinned system prompt,
  `raw.githubusercontent.com` source fetch, edit contract, difflib patch writer) is 569 lines and is not in the
  slice's deliverables; `benchmark_runs.start` refuses `baseline` with `409 arm_not_ready` until a producer port
  is planned. `gold` and `empty` — the two controls — are built.
- **Not landed at session end:** the 8 actions' registration (`actions/src/lib.rs`, `spec.rs` 2 scopes,
  `actions-derive`, `registry.rs` counts, `api/src/lib.rs`, `portfolio_roundtrip`, `served-spec.lock.json`), the two
  `worker.rs` dispatch arms, the `benchmark.reap` schedule row, and the full S17 gate. The module code exists in
  `crates/actions/src/benchmark/{mod,runs,cases}.rs` and is unregistered — the shared files are leased by
  `s19-eval-build-a` (mid-pass) then `inference-ledger-prompt-audit` (S16), which agreed to hand over with measured
  counts and the lock hash.

## Steps 8–12 integration (2026-11-09, session 2 continued — parallel with S16/S13 per the owner)

Landed after the shared-file window opened:

- **Actions registered.** `pub mod benchmark;` (actions crate), `BenchmarksRead`/`BenchmarksWrite`
  (ranks: read = member+, write = member+ like `procedures:write`), the 8 action declarations, the
  derive wire table, and the parity samples. Counts moved from S16's 216/57 to **224 actions
  (211 internal + 13 external) · 59 scopes · served-spec.lock 245 ops** (`--check-lock` exit 0).
  `registry.rs` and `api/src/lib.rs` assert 224; `portfolio_roundtrip` asserts 59. At the time of
  writing, S13's `workflows.*` registration was landing on top (its lane re-derives the totals).
- **Two dispatch arms** in `worker.rs` (`benchmark.run.poll`, `benchmark.reap`) and the
  `benchmark.reap` schedule row (`*/5 * * * *`, `DEFAULT_SCHEDULES` 15 → 16).
- **Parity samples**: one per benchmark action, with a fixture suite + two graded runs
  (`benchmark_fixture`) and a per-round queued run for `benchmark_runs.cancel`. `SANDBOX_NAMESPACE`
  is set in the test so `start` queues rather than answering 503.

Measured (the build host/`rbuild`):

| check | result |
|---|---|
| `registry` | 8/8 (224 actions, (211,13)) |
| `parity_http_mcp` | 4/4 — all 224 actions, HTTP and MCP |
| `benchmark_parity` / `benchmark_specgen` | 2/2 (555/555) · 3/3 (golden 50/50) |
| `conveyor-domain --lib benchmark` | 34/34 |
| `benchmark_rls` | 1/1 |
| `benchmark_jobs` + `prune` | 8/8 + 13/13 |
| `clippy --workspace --all-targets -D warnings` | clean |
| seed tool clippy + fmt | clean; artifact regenerated from the pinned parquet and **byte-identical** (`seed_sha256 2742…ea0a`) |
| compose `conveyor_dev` RLS probe | `benchmark_suite/instance/run/case` all `t` (enabled + forced) |

⚠️ **Parallel-lane caveat, measured:** the workspace-wide `fmt --all -- --check` and
`cargo test --workspace --locked` were run while S19's runner lane and S13's workflow lane were
mid-pass; their in-flight files (`domain/tests/eval_*`, `store/tests/eval_*`, `store/src/workflow/**`,
`store/tests/workflow_publish.rs`) were the only fmt diffs, and S13's `workflows.*` registration was
still landing in `registry.rs`. The S17 targets above are green on their own; the workspace-wide
numbers must be re-taken once those lanes settle. Nothing in that red is an S17 file.

## Final gate record (2026-11-09 ~14:25)

Every S17 target is green: `registry` 8/8 (224 actions, (211,13)); `parity_http_mcp` 4/4 over all
224 actions on both transports; `benchmark_parity` 2/2 (**555/555** banked rows); `benchmark_specgen`
3/3 (golden **50/50**); `conveyor-domain --lib benchmark` 34/34; `benchmark_rls` 1/1; `benchmark_jobs`
8/8 (the stub-Kubernetes tick starts, grades, stores the log as an S09 document and finishes a gold
control `control_ok=false`); `prune` 13/13 (the new `benchmark.reap` row included); `clippy
--workspace --all-targets -D warnings` clean; `--check-lock` exit 0 at **245** ops; the seed artifact
regenerated from the pinned parquet is byte-identical; the compose `conveyor_dev` probe reports
`benchmark_suite/instance/run/case` all `t` (enabled + forced).

⛔ **The workspace-wide `cargo test --workspace --locked` could not be taken green — twice — because
of live peer edits, measured at the time, in neither case an S17 file:**
1. 14:12:56 — `crates/actions/src/workflow/{actions,mod,views}.rs` failed to compile against a
   snapshot taken before S13's derive-macro scope entry landed. S13 reports it fixed; a fresh
   `check --workspace` at ~14:16 was **clean**.
2. 14:17 — `crates/actions/src/eval/runs.rs:264` (S19-B's lane, mid-edit) fails `E0308`
   (`variant.as_str()` returns `String`, `find_run_tx` takes `&str`; fixed by its owner).
3. 14:20 — **compiled and ran**. The only failing target is `parity_http_mcp`; at that instant its
   assertion named 13 actions without samples: S13's 6 `workflows.*` and S19-B's 7
   `eval_runs.{start,get,list,cancel}` + `eval_results.{list,get,label}`. **Every one of S17's 8
   benchmark actions was present** (never in the missing list). Cargo stops at the first failing
   target, so the binaries after `parity_http_mcp` did not run in that pass (they are covered
   individually above).
4. 14:35 — **re-measured after S13 landed its six samples**: the missing list is now exactly S19-B's
   7 `eval_runs.*`/`eval_results.*`. S13's `workflows.*` samples are present and the lock is 258 ops
   (`--check-lock` 0). The one remaining workspace red is S19-B's fixture work — its own next session
   (an approved eval with a locked split, and a filled result slot). S17 contributes nothing to it.
The last lane to settle owns the final workspace gate and the last `--write-lock`. S17's own
targets above are green; this is the shared-tree cost, not an S17 defect.

**Lock, final state (14:29):** the live spec after the peer registrations is **237 actions**, and I regenerated
`served-spec.lock.json` from it — **258 operations**, `--check-lock` exit 0, with 8 benchmark, 6 `workflows.*`,
4 `eval_runs.*` and 3 `eval_results.*` operations present. The 245-op figure above is this lane's own
224-action state; 258 is what the tree now holds.

## Live run — compute-1 (2026-11-22)

The deployment-gated proof `apps/server/tests/sandbox_live.rs` (`#[ignore]`) ran against the live
strato cluster from m4 through an SSH tunnel to the kube-apiserver. This is the P1 end-to-end receipt:
the Job object the API stored, the terminal state, the log, and the delete were observed on a real
cluster, not against the stub.

| input | value |
|---|---|
| namespace / identity | `swe-bench` / ServiceAccount `conveyor-bench` (Role `conveyor-bench-grader`), short-lived token |
| image | `swebench/sweb.eval.x86_64.django_1776_django-16493@sha256:43fbf022eb3ddbbd32edf3cbc325c8dc532b48551f78fef14c2afd1d26dde858` (`seed/benchmark/images-verified50-v1.lock.json`) |
| placement | `SANDBOX_NODE_SELECTOR=conveyor.ai/grading=compute-1`; compute-1 is untainted, so no toleration was set |
| Job | `swb-7fa599e09fc0-conveyor-live-proof` (recovered from namespace events; the test does not print it) |
| pod | `swb-7fa599e09fc0-conveyor-live-proof-xjt4m`, scheduled to **compute-1** |
| timeout | `SANDBOX_LIVE_TIMEOUT_S=900` |

```text
test the_live_sandbox_lifecycle_creates_runs_reads_logs_and_deletes ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 244.18s
```

The test asserts the stored object (digest image; `automountServiceAccountToken: false`;
`enableServiceLinks: false`; `backoffLimit: 0`; a positive `activeDeadlineSeconds`;
`ttlSecondsAfterFinished: 3600`; the compute-1 selector), waits for `Succeeded`, reads the log and finds the
runner's apply marker plus the eval proof `conveyor sandbox live proof`, then deletes the Job and
waits until the Job and its pod are gone. Cluster events corroborate the lifecycle: pod scheduled to
compute-1, image pulled by digest in 3m4s (1,240,562,520 bytes), container started, and `Job completed` at
10:02:16Z. After the run `kubectl -n swe-bench get jobs,pods` was empty (only `istio-ca-crl`,
`istio-ca-root-cert` and `kube-root-ca.crt` remained), so the test's own cleanup left nothing behind.

Run through the sanctioned m4 guard (the token was passed in the environment and never printed):

```bash
SANDBOX_NAMESPACE=swe-bench SANDBOX_API_URL=https://127.0.0.1:16443 \
SANDBOX_TOKEN="$(cat "$TOKEN_FILE")" SANDBOX_CA_PATH="$CA_FILE" \
SANDBOX_NODE_SELECTOR=conveyor.ai/grading=compute-1 \
SANDBOX_LIVE_IMAGE='swebench/sweb.eval.x86_64.django_1776_django-16493@sha256:43fbf022eb3ddbbd32edf3cbc325c8dc532b48551f78fef14c2afd1d26dde858' \
SANDBOX_LIVE_TIMEOUT_S=900 \
  ~/.claude/scripts/cargo-guard.py test -p conveyor-server --test sandbox_live -- --ignored --nocapture
```

## P4 — the workspace suite (2026-11-22)

The workspace suite ran in this PR's `ci-public` on `36967ab6` (run
[45021016396](https://github.com/nonagenticai/conveyor/actions/runs/45021016396)). The first
`checks-shard (1)` run hit the load-sensitive `wait_for("three dispatches")` timeout in
`apps/server/tests/interaction_dispatch.rs`, a file byte-identical to `main` and untouched by this
branch; the re-run of that shard is the verdict.

| job | result | evidence |
|---|---|---|
| `checks-shard (1)` (re-run) | **1914 passed, 0 failed**, 1713 skipped, 348.4 s | [job 137380614684](https://github.com/nonagenticai/conveyor/actions/runs/45021016396/job/137380614684) |
| `checks-shard (2)` | **1705 passed, 0 failed**, 1922 skipped, 196.9 s | [job 137380616212](https://github.com/nonagenticai/conveyor/actions/runs/45021016396/job/137380616212) |

Both shards are green at the same head. The only non-pass check on the PR is the duplicate
push-triggered `preflight` that was cancelled, while the dispatched preflight on the same SHA
(run `45021016048`) succeeded.

## P2/P3 — the live controls and the verification order

The empty control passed before the fix: run `01a202c4-e8ee-7c99-b5e5-dc21a39116b6`, 50/50 graded,
0 resolved, `control_ok=true`. The pre-fix gold control was 47/50 with `control_ok=false`; the three
misses are the suite's only `[pdf]`/`[eps]` instances, refused by Ghostscript 9.55 SAFER. Commit
`36967ab6` adds the scoped `/bench-bin/gs` shim and mounts it in the sandbox Job.

**Verification order (hold released 2026-11-23).** PR images are not published
(`publish-service-images` skips on a PR), and the cluster runs the digest Flux resolves from
`:latest` on `main`. The controls therefore run on the deployed service, in this order:

1. merge #11; Flux resolves the new digest and `kubectl -n conveyor rollout status
   deploy/conveyor` completes;
2. re-run the three PDF/EPS instances first (`only`), then the full gold control and the empty
   control through `conveyor admin action invoke --name benchmark_runs.start` in the deployed pod;
3. append `control_ok`, counts and run ids here.

The previous deployment digest is the rollback. If the gold control is false, the digest is rolled
back and #11 is reopened with the failure — the deployment is reversible, the evidence is not
negotiable.

## P5 — the Ghostscript shim, measured in the image (2026-11-23)

Probe `01a20773-06f4-7075-82b0-a56a2ca18a2c` (3 instances, `only`) was 0/3 after the shim merged.
Read-only pods in `swe-bench` on the three failing images (`matplotlib-23412`, `-23476`, `-24627`;
digests in `seed/benchmark/images-verified50-v1.lock.json`) show the shim **is** the resolved
`gs`: `command -v gs` → `/bench-bin/gs`, and there is no `gs` in
`/opt/miniconda3/envs/testbed/bin` to shadow it. The failure is Ghostscript itself: GPL
Ghostscript 9.55 refuses every read and write under `/testbed` (`invalidfileaccess`, `Last OS
error: Permission denied`) with no permit, with `--permit-file-read=/testbed/`,
`--permit-file-write=/testbed/`, `--permit-file-control=/testbed/`, exact-file permits and globs,
and with `-dNOSAFER` (this build ignores it). The same binary reads and writes `/tmp` normally,
and the pod is root writing `/testbed` from Python. This branch's commit replaces the permit shim
with a relay that mirrors the `/testbed` literals in matplotlib's interactive PostScript stream
under a private `/tmp` root, runs Ghostscript there, and copies the outputs back before it
forwards Ghostscript's prompt.

## Final live receipts — relay image (closed #11, recorded 2026-12-22)

These are the final post-fix live receipts recorded in the completion comments on closed issue
#11, transcribed here so the S17 benchmark evidence is auditable from the repository rather than
only from the closed issue. The historical pre-fix receipts above are unchanged.

| receipt | value |
|---|---|
| deployed image | `ghcr.io/nonagenticai/conveyor@sha256:4548be62cdb8437a0c6cdf17b7fb3dcc3484fa4d85c9294510f9e96cd7321521` (tags `sha-87de8e2`, `main-001531`, `latest`) |
| deployed git sha | `CONVEYOR_GIT_SHA=87de8e2e334b168336513870c7a7356b76c88c49` verified inside the running pod |
| rollout | Flux image policy → image update → kustomization `services` (gitops `c9eb17d1`); `deploy/conveyor` 2/2 and `deploy/conveyor-worker` 1/1 rolled out on the new digest, with `SANDBOX_NAMESPACE=swe-bench` and `SANDBOX_NODE_SELECTOR=conveyor.ai/grading=<grading-node>` intact |
| live sandbox lifecycle proof (P1) | `apps/server/tests/sandbox_live.rs`, §"Live run — compute-1 (2026-11-22)" above: `the_live_sandbox_lifecycle_creates_runs_reads_logs_and_deletes` passed (1 passed, 0 failed, 244.18 s; Job `swb-7fa599e09fc0-conveyor-live-proof` deleted with its pod). The #11 closing receipt names P1 as the live sandbox proof on the grading node; the relay deployment above ran with `SANDBOX_NODE_SELECTOR=conveyor.ai/grading=<grading-node>` |
| relay gold probe | `gold-probe-relay`, run `01a207fb-5501-7756-bc84-b38e9d082e32`: the three matplotlib instances (23412, 23476, 24627) → **3/3 resolved**, succeeded 10:40:14Z; all three Jobs ran on the grading node |
| gold control (`control-gold-relay`) | run `01a207fe-ad91-7ffb-91f7-a931a3fb265b` — n=50, n_graded=50, n_resolved=50, `control_ok=true` |
| empty control (`control-empty-relay`) | run `01a207fe-be5d-7ae6-8921-13252a9fb0ba` — n=50, n_graded=50, n_resolved=0, `control_ok=true` |
| workspace suite (P4) | `ci-public` run [45021016396](https://github.com/nonagenticai/conveyor/actions/runs/45021016396) on `36967ab6`: `checks-shard (1)` **1914 passed, 0 failed** (1713 skipped, 348.4 s) and `checks-shard (2)` **1705 passed, 0 failed** (1922 skipped, 196.9 s); the dispatched preflight on the same SHA (run `45021016048`) succeeded |

The relay fixed the three matplotlib PDF/EPS cases (`gold-probe-relay` 3/3), so the gold control is
50/50 and the empty control is 0/50, both `control_ok=true`, on the deployed relay image
`sha256:4548be62` / `main@87de8e2e`. Closed on these live receipts with PR #614 merged (`87de8e2e`,
the relay image). PR #584 merged the pre-relay image `bf2bb4c6`, whose gold probe was 0/3 (probe
`01a20773-06f4-7075-82b0-a56a2ca18a2c`).

