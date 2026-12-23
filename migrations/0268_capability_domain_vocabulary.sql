-- 0268_capability_domain_vocabulary.sql — (renumbered from 0232 at the 2026-12-21 merge over main's 0232_tenant_service_endpoint_v2.sql) the seven tenant-editable default capability domains
-- and the 9 → 7 remap (conveyor#3147, C-U1; absorbs DU2).
--
-- Expand-only data move. Seven default domain codes are seeded for every tenant as editable
-- defaults (no CHECK freezes the code set), every existing capability is remapped from the
-- former nine codes by the corrected map, and the legacy nine rows are deleted only when no
-- capability references them. Tenant custom codes and tenant-edited labels are never rewritten:
-- the default insert is `ON CONFLICT DO NOTHING`, and the trigger ensures defaults only where
-- absent. The prior release's lazy ensure of the nine codes still runs after this migration
-- (the schema admits any `^[a-z][a-z0-9_]*$` code), so an application-only rollback stays
-- runnable.
--
-- The corrected 9 → 7 map (00-decisions/02-capability-catalogue-decision.md §3d):
--   content, website, marketing, sales_crm → market_content
--   operations                              → organisation_governance
--   fulfilment                              → delivery_operations
--   conversation                            → platform_tools
--   research, money                         → measurement_data
--
-- The data move lifts FORCE on the touched tables for the duration of the transaction only
-- (0173/0020's measured rule): an owner-run migration sees zero rows under FORCE, so the
-- inserts and remap would be silent no-ops. A failure rolls the whole migration back and
-- restores FORCE.

-- ── FORCE off for the data move only (0187/0188's pattern) ──────────────────────────────
ALTER TABLE capability        NO FORCE ROW LEVEL SECURITY;
ALTER TABLE capability_domain NO FORCE ROW LEVEL SECURITY;

-- ── 1. The seven default domains, for every tenant ──────────────────────────────────────
-- ON CONFLICT DO NOTHING preserves a tenant's existing row, including an edited label or a
-- tenant-added code that happens to carry one of these default codes.
INSERT INTO capability_domain (tenant_id, code, label)
SELECT t.id, d.code, d.label
  FROM tenant t
  CROSS JOIN (VALUES
      ('strategy_architecture',   'Strategy & architecture'),
      ('programme_benefits',      'Programme & benefits'),
      ('organisation_governance', 'Organisation & governance'),
      ('delivery_operations',     'Delivery & operations'),
      ('market_content',          'Market & content'),
      ('measurement_data',        'Measurement & data'),
      ('platform_tools',          'Platform & tools')
  ) AS d(code, label)
ON CONFLICT (tenant_id, code) DO NOTHING;

-- ── 2. Remap every capability from the legacy nine to the seven ─────────────────────────
UPDATE capability c
   SET domain_id = nd.id
  FROM capability_domain legacy
  JOIN capability_domain nd
    ON nd.tenant_id = legacy.tenant_id
   AND nd.code = CASE legacy.code
       WHEN 'content'      THEN 'market_content'
       WHEN 'website'      THEN 'market_content'
       WHEN 'marketing'    THEN 'market_content'
       WHEN 'sales_crm'    THEN 'market_content'
       WHEN 'fulfilment'   THEN 'delivery_operations'
       WHEN 'operations'   THEN 'organisation_governance'
       WHEN 'conversation' THEN 'platform_tools'
       WHEN 'research'     THEN 'measurement_data'
       WHEN 'money'        THEN 'measurement_data'
   END
 WHERE c.tenant_id = legacy.tenant_id
   AND c.domain_id = legacy.id
   AND nd.code IS NOT NULL;

-- ── 3. Delete the legacy rows only when no capability references them ───────────────────
DELETE FROM capability_domain d
 WHERE d.code IN ('content', 'website', 'marketing', 'sales_crm', 'fulfilment',
                  'conversation', 'research', 'money', 'operations')
   AND NOT EXISTS (
       SELECT 1 FROM capability c WHERE c.domain_id = d.id
   );

-- ── 4. The compatibility floor (0188's pattern): defaults only, fallback chosen ──────────
-- The trigger ensures the seven default rows only where absent (`ON CONFLICT DO NOTHING`), so
-- tenant labels and custom codes survive, and chooses `organisation_governance`; when that code
-- is absent it falls back to the tenant's first domain by code.
CREATE OR REPLACE FUNCTION ensure_capability_default_domain() RETURNS trigger
LANGUAGE plpgsql
AS $$
BEGIN
    IF NEW.domain_id IS NULL THEN
        INSERT INTO capability_domain (tenant_id, code, label)
        VALUES
            (NEW.tenant_id, 'strategy_architecture',   'Strategy & architecture'),
            (NEW.tenant_id, 'programme_benefits',      'Programme & benefits'),
            (NEW.tenant_id, 'organisation_governance', 'Organisation & governance'),
            (NEW.tenant_id, 'delivery_operations',     'Delivery & operations'),
            (NEW.tenant_id, 'market_content',          'Market & content'),
            (NEW.tenant_id, 'measurement_data',        'Measurement & data'),
            (NEW.tenant_id, 'platform_tools',          'Platform & tools')
        ON CONFLICT (tenant_id, code) DO NOTHING;

        SELECT id INTO NEW.domain_id
          FROM capability_domain
         WHERE tenant_id = NEW.tenant_id
         ORDER BY (code = 'organisation_governance') DESC, code
         LIMIT 1;
    END IF;
    RETURN NEW;
END;
$$;

ALTER TABLE capability        FORCE ROW LEVEL SECURITY;
ALTER TABLE capability_domain FORCE ROW LEVEL SECURITY;
