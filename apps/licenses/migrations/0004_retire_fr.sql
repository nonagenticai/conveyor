-- 0004: retire the FR (Foundation Reasoning) app catalogue and tenant owner `fr`.
--
-- Owner decision 2026-12-17: full FR retirement. The `fr` and `fr-frontend` apps, their plans,
-- licences, tokens and bundle memberships go, the `fr` tenant owner goes, and references that
-- only ever granted FR powers go with it. Forward-only data migration; no DDL.
--
-- LIVE STATE MEASURED 2026-12-17 (before the operator applied this SQL live; the
-- operator-run retirement and tenant erase then left the migration a no-op):
--   app `fr` (12 active licences, 19 revoked) and `fr-frontend` (4 active, 6 revoked) = 41
--   licences; 6 plans; 4 bundle_app rows; 45 app_issuer rows naming owner `fr` (the two FR apps
--   plus 43 surviving apps where `fr` was a legacy co-issuer alongside the app's real issuer);
--   7 api_client rows owned by `fr`; 13 tenants owned by `fr`; 34 tenant_app_grant rows with
--   grantee `fr`; 9 tenant_dependency_grant rows; 3 bundle_caller and 6 bundle_ensurer rows;
--   1 realm_owner row (`fr` realm). All of those reference `tenant_owner(key)` by RESTRICT FK,
--   so every one must be removed or rehomed before the owner row can be deleted.
--
-- SURVIVING CLIENTS: four live service clients were owned by `fr` and are reassigned to the
-- surviving `platform` owner (the `conveyor-backend` client had owner `fr` since 2026-11-09):
--   secure-apps/conveyor-backend, portal/provisioning-backend,
--   secure-apps/provisioning-backend, secure-apps/provisioning-bundle-minter.
-- The dead FR-only clients (portal/fr-backend, secure-apps/fr-backend,
-- secure-apps/fr-bundle-minter) are deleted.
--
-- TENANTS: tenants still owned by `fr` move to `platform` (the owner of the fleet's shared
-- tenants); the retired `claude` tenant is erased by the live operator run before deploy. The
-- two partial unique indexes over live tenants -- (owner_key, name) WHERE archived_at IS NULL
-- and (owner_key, external_ref) WHERE external_ref IS NOT NULL AND archived_at IS NULL -- admit
-- the move because no active platform tenant shares a name or external_ref with an active fr
-- tenant; a future collision makes the migration fail loudly rather than dropping data.
--
-- FRESH DATABASE: every statement selects nothing and writes nothing, except the guarded
-- `platform` owner insert. Re-running is a no-op: deletes are idempotent and the update matches
-- only rows still owned by `fr`.

-- 0. The surviving owner the reassigned rows need (FK RESTRICT). Only inserted when there are
--    fr-owned rows to move, so a fresh database stays row-free.
INSERT INTO tenant_owner (key, display_name)
SELECT 'platform', 'Platform (internal, service and test tenants)'
 WHERE EXISTS (SELECT 1 FROM tenants WHERE owner_key = 'fr')
    OR EXISTS (SELECT 1 FROM api_client WHERE owner_key = 'fr')
ON CONFLICT (key) DO NOTHING;

-- 1. Rehome the four live service clients, then delete the dead FR-only clients.
UPDATE api_client
   SET owner_key = 'platform'
 WHERE owner_key = 'fr'
   AND (realm, client_id) IN (
       ('secure-apps', 'conveyor-backend'),
       ('portal', 'provisioning-backend'),
       ('secure-apps', 'provisioning-backend'),
       ('secure-apps', 'provisioning-bundle-minter')
   );
DELETE FROM api_client WHERE owner_key = 'fr';

-- 2. Remove FR's non-catalogue grants, privileges and realm ownership.
DELETE FROM tenant_app_grant WHERE grantee_owner_key = 'fr';
DELETE FROM tenant_dependency_grant WHERE owner_key = 'fr';
DELETE FROM bundle_caller WHERE owner_key = 'fr';
DELETE FROM bundle_ensurer WHERE owner_key = 'fr';
DELETE FROM app_requires WHERE caller_owner_key = 'fr';
DELETE FROM realm_owner WHERE owner_key = 'fr';

-- 3. Move every remaining tenant owned by `fr` to the surviving `platform` owner.
UPDATE tenants SET owner_key = 'platform' WHERE owner_key = 'fr';

-- 4. Delete the FR app catalogue and everything that hangs off the two apps.
DELETE FROM token
 WHERE license_id IN (
     SELECT l.id
       FROM license l
       JOIN app a ON a.id = l.app_id
      WHERE a.key IN ('fr', 'fr-frontend')
 );
DELETE FROM license
 WHERE app_id IN (SELECT id FROM app WHERE key IN ('fr', 'fr-frontend'));
DELETE FROM bundle_app
 WHERE app_id IN (SELECT id FROM app WHERE key IN ('fr', 'fr-frontend'));
DELETE FROM offering
 WHERE app_id IN (SELECT id FROM app WHERE key IN ('fr', 'fr-frontend'));
DELETE FROM app_requires
 WHERE app_id IN (SELECT id FROM app WHERE key IN ('fr', 'fr-frontend'))
    OR required_app_id IN (SELECT id FROM app WHERE key IN ('fr', 'fr-frontend'));
DELETE FROM app_issuer
 WHERE app_id IN (SELECT id FROM app WHERE key IN ('fr', 'fr-frontend'));
DELETE FROM plan
 WHERE app_id IN (SELECT id FROM app WHERE key IN ('fr', 'fr-frontend'));
DELETE FROM app WHERE key IN ('fr', 'fr-frontend');

-- 5. Drop every remaining appointment of the retired owner as an app issuer (legacy co-issuer
--    rows on surviving apps; each surviving app keeps its real issuer).
DELETE FROM app_issuer WHERE owner_key = 'fr';

-- 6. Retire the owner row itself.
DELETE FROM tenant_owner WHERE key = 'fr';
