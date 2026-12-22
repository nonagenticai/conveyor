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

Read-only cluster probe (control-plane host address redacted, no write action):

```bash
ssh -i <documented-operator-key> admin@<control-plane-host> \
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

## 7. Re-probe 2026-12-22 — old-practice stores on the master Postgres primary, backups and retained databases

**Privacy redaction (2026-12-22).** Host addresses, the operator SSH key path, node names and
backup host paths are replaced with role aliases (`the master Postgres primary`,
`the control-plane node`, `the backup host`, `<backup-path>`); commands, database names,
counts, rows and sha256s are unchanged.

The earlier probes (§1–§6) searched local checkouts, local containers, cluster pods and the local
snapshot. This re-probe checked the live master Postgres primary, the pre-19 upgrade dump, the
retained Twenty CRM backup and the readable old-practice side stores. All commands were read-only
(`sudo -u postgres psql ... SELECT`, `sha256sum`, `tar tzf`, `tar xzf` on a copy); the Twenty
backup was restored in a throw-away local `postgres:15` container for read-only queries.

1. **Master Postgres database list** (the master Postgres primary, service host redacted, PostgreSQL 19):
   `SELECT datname FROM pg_database WHERE datistemplate=false` → 33 databases: agent, agent_demo,
   artifact_registry, bdd_playwright, bdd_playwright_service, billing, books_fulfillment, carebus,
   carebus_demo, chat_bridge, chat_bridge_merqi, coding_core, commonpractice, conveyor, cp_coaching,
   discovery, grafana, inference_router, kata_n8n, keycloak, licenses, listmonk, media_discovery,
   merqi_edge, nonagenticai_mcp_server, postgres, provisioning, scientific_processor, secrets,
   strata_ingest, strata_rag, tsymeon_booking, tts_gateway.
   **Absent:** `sales`, `rmt_sales`, `rmt_marketing`, `twenty`, `w2v_orchestrator`. The gitops
   archive `docs/archive/retired-services-2026-11-04/README.md` records the marketing/sales DBs as
   left on master in Nov 2026; they are no longer present.
2. **Pre-19 upgrade dump** (the backup host, `<backup-path>/pre19-20261201T135028Z.sql.gz`):
   `zcat ... | grep '^CREATE DATABASE'` → the same 33 database names; none of the five absent
   stores is in it either.
3. **Twenty CRM PVC backup** (the master host, `<backup-path>/twenty-pvc-2026-11-18.tgz`, 498 MB, sha256
   `7bf92229bd7ecca0c8f468789037c22093e4eadcccfac1e2c5a6bfd13e4ec07c`; also on the backup host): extracted
   `twenty-db/pgroot/data` (`PG_VERSION` 15), started read-only in local `postgres:15`
   (`-c shared_preload_libraries= -c ssl=off -c hba_file=/var/lib/postgresql/data/pg_hba.conf`).
   Database `default` (108 MB): 463 `core` tables, 6 workspaces:
   - `YCombinator` (`workspace_3ixj...`): 50 seeded demo opportunities created 2026-06-14 11:17:13
     in the same second (Apple product names), 1200 persons, 1800 notes/tasks — **seed demo**,
     excluded;
   - `RaiseMyTickets (tenant-dev)` (`workspace_7ocm...`): 9 opportunities, 10 notes, 16 tasks, 159
     timeline activities; 3 opportunities with linked touches: Proefzorg closed deal 5 notes + 3
     tasks = 8, Proeflead open deal 3 notes + 1 task = 4, Seeded `Slice5 Demo Deal` 2 notes;
   - `Merqi` (`workspace_4ul9...`): 1 closed deal `Nonagentic BV — Merqi — Autonomous GTM Engine`
     with 7 linked touch rows (5 notes incl. `Operator note: demo provenance (2026-10-05)` + 2
     tasks); 47 claims, 19 personas, 19 segments, 30 competitor profiles, 4 positioning
     statements; 5 notes, 3 tasks, 1 company, 1 person;
   - `George Dekker`, `fr-test (tenant-00000001)`, `Netcare`: 6 seeded bulk-created opportunities
     each with 0 linked touches (Netcare batch created 2026-10-06 12:32:11).
   Queries and full rows: `measurements-2026-12-22.json` `sources.twenty_crm`.
4. **`chat_bridge_merqi`** (master Postgres; old merqi.nl chat widget): tables `sessions` (24),
   `messages` (65: assistant 33, visitor 26, george 6), `blocked_ips` (0). 13 sessions have a
   visitor first message followed by an assistant/george response; response seconds 2.777..19.507,
   median 3.788 (all range 2026-07-08..2026-11-01); 30-day window 2026-10-05..2026-11-04: 4
   sessions, median 3.529 s.
5. **`listmonk`** (master Postgres; newsletter ESP): campaigns 4 (1 draft, 3 finished 2026-06-30),
   subscribers 5, `campaign_views` 0, `link_clicks` 0, `bounces` 0; `campaigns` schema has no
   spend/budget column. `merqi_edge` has only `edge_outbox` (0 rows).
6. **Committed conveyor snapshot** (generated 2026-12-21T08:18:20Z): `measure.json`
   `inference.totals`: calls 3017, `cost_usd` 7.115312, `tool_cost_usd` 0.123516, unpriced calls
   98; `artefacts.json`: 2208 documents (all `publishable=true` and `published_at` set), 311
   governed assets; `work.json`: 540 runs (`failed` 449, `succeeded` 63, `cancelled` 20, `running`
   4, `waiting_approval` 4; `error_class` process_step_failed 429, workflow_failed 16, crashed 4),
   created 2026-11-14T18:57Z..2026-12-21T07:49Z; `ops.json`: 7 incidents, 4 with `detected_at`
   (ops-proof 3, conveyor 1: 2026-12-04 rollout pull failure).
7. **Sibling repos**: `sales_app`, `marketing`, `twenty`, `w2v_orchestrator`, `growth` checkouts
   have no `.db`/`.sqlite`/`.dump`/`.csv` files and no worktrees; git log on `--all` finds no
   baseline/export commit.

## Conclusion of probes

Old-practice runtime data is not in the local checkouts or cluster pods, but it is **not** wholly
gone: the Twenty CRM backup and the `chat_bridge_merqi` / `listmonk` databases are readable on the
estate, and the committed conveyor snapshot carries the cross-check surfaces. Measured on
2026-12-22: BL-01 3.529 s median lead response (chat_bridge_merqi, n=4 in the 30-day window;
3.788 s all 13 sessions), BL-03 8 manual touches per closed deal (Proefzorg, n=1 non-demo deal),
BL-04 0.003223 USD per published output and BL-05 5.5 failed runs/week (rate 0.5366, 41 runs over
4 weeks). BL-02 remains `unavailable` (marketing store absent; listmonk has no spend/lead
linkage). Owner disposition stays pending; no owner/approval row is written.
