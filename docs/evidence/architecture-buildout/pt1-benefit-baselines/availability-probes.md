# PT-1 availability probes — BL-01…BL-05 (conveyor#3186)

Read-only probes run from the `architecture-buildout` worktree on 2026-12-22. No live write,
migration, database connection or GitHub write ran. These probes establish what is and is not
readable locally; they are **not** benefit measurements.

## 1. Old-practice application data files (BL-01, BL-02, BL-03, BL-04, BL-05)

Query (run in `~/Movies/nonagenticai`):

```bash
for d in sales_app marketing twenty w2v_orchestrator; do
  echo "== $d"
  find "$HOME/Movies/nonagenticai/$d" -maxdepth 3 \
    \( -name '*.db' -o -name '*.sqlite*' -o -name '*.dump' -o -name '*.csv' \)
done
```

Result: no files matched in any of the four checkouts (`== sales_app`, `== marketing`,
`== twenty`, `== w2v_orchestrator` each returned an empty result). The checkouts carry source,
migrations and compose definitions only.

## 2. Running local stores and cluster pods

Query:

```bash
docker ps --format '{{.Names}}\t{{.Image}}' | grep -Ei 'sales|marketing|w2v|twenty|growth'
```

Result: `(no matching container)`. The only running local Postgres containers are the conveyor
and agent development databases; no old-practice application container is running.

Read-only cluster probe (control plane `100.81.177.99`, no write action):

```bash
ssh -i ~/.ssh/strato-vps admin@100.81.177.99 \
  "sudo KUBECONFIG=/etc/rancher/k3s/k3s.yaml kubectl get pods -A --no-headers | grep -Ei 'sales|marketing|w2v|twenty|growth'"
```

Result: `(no matching pod)`. No old-practice application pod is present in the cluster.

## 3. Stores declared by the old-practice sources

| Source store | Declared by | Result |
|---|---|---|
| sales application store | `~/Movies/nonagenticai/sales_app/.env.example:11-15` | `POSTGRES_SERVER=sales-postgres:5432`, database `rmt_sales`; definition only, no store data locally |
| marketing application store | `~/Movies/nonagenticai/marketing/docker-compose.dev.yml:17`, `:45-51` | `postgresql://rmt_marketing:…@marketing-postgres:5432/rmt_marketing`; definition only, no store data locally |
| CRM store (Twenty) | `~/Movies/nonagenticai/sales_app/docker-compose.dev.yml:147`, `:169-176` | `postgres://twenty:…@twenty-postgres:5432/twenty`; definition only, no store data locally |
| w2v orchestrator store | `~/Movies/nonagenticai/w2v_orchestrator/docker-compose.yml:5`, `:21`, `:136` | `postgresql+psycopg://postgres:…@w2v_orchestrator_postgres:5432/w2v_orchestrator`; definition only, no store data locally |

## 4. Named source definitions present in the checkouts

| Reference | Present at | Note |
|---|---|---|
| w2v `runs` table (`status`, `failure_class`) | `~/Movies/nonagenticai/w2v_orchestrator/src/database/models.py:1024` (`Run`), `:1097` (`status`), `:1114` (`failure_class`) | schema definition only; no rows |
| w2v `run_usage` table (`cost_usd`) | `~/Movies/nonagenticai/w2v_orchestrator/src/database/models.py:1414` (`RunUsage`), `:1474` (`cost_usd`) | schema definition only; no rows |
| w2v metering writer | `~/Movies/nonagenticai/w2v_orchestrator/src/services/llm/metering.py:122`, `:160`, `:183` | writes `RunUsage` rows; no metered data locally |
| conveyor `inference_usage.report` | `crates/actions/src/inference/usage.rs:15` | registered action, `effect = "read"` |
| conveyor `billing.rollup` | `crates/actions/src/integrations/external.rs:2477` | registered action, `effect = "read"` (the issue baseline cites `:276` on main@6638; line moved on this branch) |

## 5. Local committed read-only data snapshot (`docs/design/data/`, generated_at 2026-12-21T08:18:20Z)

Queries and results:

1. `docs/design/data/work.json`:
   - runs count: **540**; status counts: `failed=449`, `succeeded=63`, `cancelled=20`,
     `running=4`, `waiting_approval=4`; created_at range `2026-11-14T18:57:40Z` to
     `2026-12-21T07:49:33Z`; `error_class`: `process_step_failed=429`, `None=89`,
     `workflow_failed=16`, `crashed=4`, `cancelled=2`.
   - These are conveyor workflow runs; the rows have `error_class`, not `failure_class`, and are
     not the old-practice marketing/sales flow runs named by BL-05.
2. `docs/design/data/ops.json`:
   - incident cards **7**; **4** carry `detected_at` and a `service` (`ops-proof` ×3, `conveyor`
     ×1); the other 3 are probe/test cards with no `detected_at`/`service`. No marketing/sales flow
     incident is recorded.
3. `docs/design/data/msp.json`:
   - benefit profile references: `B1`, `B2`, `B3`, `B4`, `B5`, `B6`, `B7`, `B8`, `B9`, `B10`,
     `B11`, `B12`, `B-LOOP`. No profile reference is `BL-01…BL-05`.
   - B10 profile `01a27f47-4899-7328-aeee-80f416ff1699` is `draft`; its baseline evidence note
     reads "no production run is metered yet". Its numeric placeholder is **not** a BL-04
     measurement and is not used as one.
   - The live `B8` profile is the Gemba Walk profile (`01a21af9-cfcd-73ab-8eff-39cab33f7525`);
     the M3/M4 marketing B8 has no live profile (`docs/plans/benefits/README.md` §The B8 collision).
4. `docs/design/data/measure.json`:
   - `inference.totals`: `calls=3017`, `prompt_tokens=46900798`, `completion_tokens=987097`,
     `cost_usd=7.115312`, `unpriced_calls=98`; note: tenant-wide inference ledger, not
     `run_usage.cost_usd` per produced deliverable, and no production-run deliverable set or
     calendar-month production window is recorded.

## 6. Window boundary probes

- `grep -rn -i 'design freeze' docs/plans/merqi` → only `docs/plans/merqi/M1/benefit-baselines.md:22`
  itself (the BL-01 window text). No M2 design-freeze date is recorded.
- `grep -rn -i 'campaign cycle' docs/plans/merqi` → only
  `docs/plans/merqi/M1/benefit-baselines.md:23` itself (the BL-02 window text). No campaign-cycle
  dates or spend records are recorded.
- `docs/plans/merqi/M0/decisions/D4-fresh-build-posture.md:33` records that the old applications
  are left untouched operationally (no freeze, no archive, no traffic change), so no operational
  freeze date can be derived from that decision either.

## Conclusion of probes

None of the five named old-practice/runtime sources exposes readable rows or logs in this
worktree, in the local checkouts, in local containers, or in local read-only snapshots. All five
baselines therefore remain **`unavailable`** and require the owner's disposition
(`owner_disposition_status: pending`); no value, zero, target or realization is recorded.
