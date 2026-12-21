# T20 — live Postgres forward-only read-back (issue #3142, T20P1.2)

- Captured: 2026-12-21T05:44:48Z
- Delivery head: `2aaaf2dd37a1053a04ed87af047cb2b6f2887920` (slice `slice/spec-v2-wave2/3142-t20`, base lane head `214200a300`)
- Channel: sanctioned SSH tunnel from this workstation to the control-plane host's Postgres
  (`ssh -i <ssh-key> -N -L <local-port>:127.0.0.1:5432 <admin>@<control-host>`), read-only SELECTs
  only. Writes: none.
- Tenant GUC: `set app.current_tenant='01a1cf6d-23af-7e0e-8b07-89c8f06bafb4'` (tenant
  `nonagentic`) — FORCE RLS applies to the runtime role, so every schema/table query ran with the
  tenant GUC set.
- Roles: schema/table/column queries as `conveyor_runtime` (RLS enforced); the migration ledger
  read as `conveyor_migrate` (the runtime role has no privilege on `_sqlx_migrations`).
- Connection settings (no credential written): host `127.0.0.1` port `55480` database `conveyor`;
  runtime role `conveyor_runtime`, ledger role `conveyor_migrate`.

## Query 1 — the three T20 migrations in `_sqlx_migrations` (forward-only ledger)

```sql
-- role: conveyor_migrate
select version, description, success, installed_on, encode(checksum,'hex') as checksum
from _sqlx_migrations where version in (119,121,122) order by version;
```

Result:

```
119|organisation position|t|2026-12-01 07:03:01.729207+01|5058af3d1915c71a177fd9343b3b5fca72bd45830016af3f21a57e08d25ee2f457fbc115f6bd041dd2a5e201811d4155
121|organisation raci|t|2026-12-01 16:28:50.190342+01|69816cc8fc885bc3e2b388a6b273fbea9ef7b38b9639400661f20d82cc566c1480214440f58cb3042f57cf8063969db7
122|collaboration|t|2026-12-02 15:21:24.173003+01|a384f7623381356ed39e56f0f6b55f711bc134b9108d9e7924c1b2938b7656e6f14777ff71b5752f1993550dbf5890e5
```

Ledger state: `select max(version), count(*) from _sqlx_migrations;`

```
233|228
```

Migration 0119 (`organisation position`) was installed 2026-12-01, 0121 (`organisation raci`)
2026-12-01, 0122 (`collaboration`) 2026-12-02, all `success = t`. Later forward migrations add
columns to `position` (0123 `portfolio_id`; 0144 `value_stream_id`/`tranche_id`/`team_id`; 0209
constraints) and never recreate the T20 tables; the schema read below is the current live one.

## Query 2 — the T20 tables and their FORCE RLS state

```sql
set app.current_tenant='01a1cf6d-23af-7e0e-8b07-89c8f06bafb4';
select c.relname, c.relrowsecurity, c.relforcerowsecurity
from pg_class c join pg_namespace n on n.oid=c.relnamespace
where n.nspname='public' and c.relname in
  ('position','position_authority','position_delegation','raci_assignment',
   'collaboration_request','message_thread','message')
order by c.relname;
```

Result (`relname|relrowsecurity|relforcerowsecurity`):

```
collaboration_request|t|t
message|t|t
message_thread|t|t
position|t|t
position_authority|t|t
position_delegation|t|t
raci_assignment|t|t
```

Every T20 table exists in the live database with RLS enabled and forced; `message` also carries
its RLS from migration 0005.

## Query 3 — `message` seat-addressing columns added by 0122

```sql
set app.current_tenant='01a1cf6d-23af-7e0e-8b07-89c8f06bafb4';
select column_name, data_type, is_nullable
from information_schema.columns
where table_schema='public' and table_name='message'
  and column_name in ('from_position_id','to_position_id','thread_id','intent')
order by column_name;
```

Result (`column_name|data_type|is_nullable`):

```
from_position_id|uuid|YES
intent|text|YES
thread_id|uuid|YES
to_position_id|uuid|YES
```

## Query 4 — column count per T20 table

```sql
set app.current_tenant='01a1cf6d-23af-7e0e-8b07-89c8f06bafb4';
select table_name, count(*) from information_schema.columns
where table_schema='public' and table_name in
  ('position','position_authority','position_delegation','raci_assignment',
   'collaboration_request','message_thread')
group by table_name order by table_name;
```

Result (`table_name|column_count`):

```
collaboration_request|13
message_thread|14
position|23
position_authority|8
position_delegation|10
raci_assignment|10
```

## Verdict

The live primary carries migrations **0119**, **0121** and **0122** applied forward-only
(`_sqlx_migrations.success = t`), the tables `position`, `position_authority`,
`position_delegation`, `raci_assignment`, `collaboration_request`, `message_thread` exist, and
`message` carries the four seat-addressing columns `from_position_id`, `to_position_id`,
`thread_id`, `intent`. All T20 tables have FORCE RLS.
