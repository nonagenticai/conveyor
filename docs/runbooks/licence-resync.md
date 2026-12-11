# Licence resync — the `licence.sync` job

The conveyor entitlement is read only from the local `app_licence` row, never fetched on a
request path. The `licence.sync` job is what refreshes that row from the licences service. When
the row goes stale, every licence-gated request is refused with the problem code
`licence_required` (the refusal's own slug `licence_stale` is recorded in the log), and the
refusal names this runbook (`docs/runbooks/licence-resync.md`) as the manual route.

## What the refusal means

`LicenceRefusal::Stale` in `crates/auth/src/licence.rs` refuses any row whose `checked_at` is
older than `LICENCE_MAX_AGE_SECS` = 3600 seconds. The message carries the measured age and
3600, names the `licence.sync` job (scheduled every 5 minutes) and points here.

The window is twelve missed five-minute runs: it survives one outage, yet a revoked
entitlement cannot outlive an hour.

## The job, its writer and its schedule

- Job kind: `licence.sync`.
- Sync client: `LicenceSyncClient::fetch` in `crates/auth/src/licence.rs` — one
  `GET /licenses/active?tenant_id=&app_key=` with the service-to-service bearer.
- The production writer: `upsert` in `crates/store/src/licence.rs` writes `app_licence` and
  stamps `checked_at = now()` (the `APP_ENV`-gated dev seed writes one fixture row too).
- The one-off provision write: the tenant `create` route in `crates/api/src/routes/platform.rs`
  syncs once after provisioning; a failure there is logged and left to the periodic job.
- Default schedule: `("licence.sync", "*/5 * * * *")` in `DEFAULT_SCHEDULES` in
  `crates/store/src/schedule.rs`.
- Materialisation: the `licence.sync` arm in `apps/server/src/worker.rs` claims the materialised
  job and runs the fetch + upsert; the same worker's schedule tick materialises each due row, so
  an enabled schedule row is all that is needed.

`LICENCES_BASE_URL` must be set in the deployment. Unset, every `licence.sync` job fails
**permanently** with `LICENCES_BASE_URL is not set; licence.sync cannot run` — the fix is a
deployment change (set the variable and restart the worker), not a retry.

## Manual trigger

The HTTP surface is licence-gated, so the sanctioned route while the row is stale is the pod's
admin CLI, which invokes the same action engine as `POST /api/actions/<name>/invocations`:

1. List the tenant's failed or dead jobs and find the `licence.sync` one:

   ```bash
   echo '{"status":"dead"}' | conveyor admin action invoke --tenant <tenant-slug> \
       --name jobs.list --input /dev/stdin
   ```

   Repeat with `{"status":"failed"}` if the dead list is empty.

2. Retry that job by id:

   ```bash
   echo '{"id":"<job-id>"}' | conveyor admin action invoke --tenant <tenant-slug> \
       --name jobs.retry --input /dev/stdin
   ```

3. If the schedule row is absent or disabled, re-arm it — the worker materialises the next due
   tick:

   ```bash
   echo '{"kind":"licence.sync","cron":"*/5 * * * *","enabled":true}' | \
       conveyor admin action invoke --tenant <tenant-slug> \
       --name schedules.upsert --input /dev/stdin
   ```

A successful resync shows a fresh `checked_at` and an INFO `licence.sync` line carrying the
tenant and the synced status in the worker log; the licence-gated routes pass `RequireLicence`
again.

## What is not sanctioned

Direct `app_licence` writes are not a resync route: the row is the synced, authoritative value,
and a hand-set `checked_at` would assert a confirmation the licences service never gave. The one
direct-SQL step in CI — the keeper in `scripts/ci/tests/walk_game_e2e.sh` — is a fixture bypass
for the walk suite, not an operator procedure.
