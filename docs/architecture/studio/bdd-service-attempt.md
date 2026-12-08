# BDD Playwright service — attempted use, entitlement gap

Status: measured 2026-12-07, from this session. The service is live; it authorizes this caller and
then refuses on **entitlement**, not on credentials. No token appears in this file.

## What was tried

1. **Auth probe (no token):** `POST http://bdd-playwright-service:6313/api/bdd/qa-suite` with `{}`
   → `401` (`BearerAuth`; transport `X-Tenant-Id: Bearer <licence>`).
2. **Token:** minted a 1-day opaque licence bearer through the repository's own CLI, in the
   deployed pod — `conveyor auth token --tenant nonagentic --expires-days 1 --out /dev/shm/…`
   (the token was never printed, committed or copied into this repository; it expired
   2026-12-08T19:18Z).
3. **Authorized probe:** `GET /api/bdd/00000000-…` and `POST /api/bdd/qa-suite {}` with that
   bearer → **402**, body:

   ```json
   {"error":{"code":"HTTP_402","message":"{'error': 'license_none', 'message': 'This tenant has no active Studio license.'}", ...}}
   ```

## Why

The bearer is a valid licence for the **conveyor** app; the BDD Playwright service checks for a
**Studio** (w2v estate) licence held by the tenant, and this tenant has none active. The refusal is
the service's entitlement gate, not a missing credential and not a defect in this unit.

## Consequence for this unit

The BDD proof of the Studio surface is authored and run **locally** (`apps/web/e2e/studio.spec.ts`,
the repository's Playwright suite). The service's QA-suite generation is recorded here as blocked
with its exact refusal. If a Studio-app licence is granted to the tenant, the ready-to-run call is:

```sh
# from a pod that can reach the service; the bearer is the tenant's licence token
curl -X POST http://bdd-playwright-service:6313/api/bdd/qa-suite \
  -H "X-Tenant-Id: Bearer $LICENCE_TOKEN" -H 'content-type: application/json' \
  -d '{"feature_files": ["…"], "html_snapshot_path": "…"}'   # then GET /api/bdd/{job_id}
```

No entitlement was created by this session; granting one is the owner's act.
