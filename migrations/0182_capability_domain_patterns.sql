-- 0182_capability_domain_patterns.sql — capabilities carry a domain and their action coverage
-- (#2377 P3a).
--
-- `capability.domain_id` was added nullable by 0174. This migration gives it a vocabulary: nine
-- domains per tenant, ensured lazily by the store, plus the action patterns a capability covers
-- (`action_patterns`), the input to the action → capability resolver.
--
-- The nine rows are inserted for every tenant that already has a capability and every capability is
-- backfilled to that tenant's `operations` domain, so `domain_id` can become NOT NULL without
-- inventing a tenant. `capability_domain` carries the same ENABLE/FORCE RLS and `tenant_isolation`
-- policy as every other tenant table (0165/0128 pattern).
--
-- The data move lifts FORCE on the touched tables for the duration of the transaction only
-- (0173/0020's measured rule): an owner-run migration sees zero rows under FORCE, so the inserts
-- and backfill would be silent no-ops. A failure rolls the whole migration back and restores FORCE.

CREATE TABLE capability_domain (
    id         uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id  uuid NOT NULL DEFAULT app_current_tenant(),
    code       text NOT NULL CHECK (code ~ '^[a-z][a-z0-9_]*$'),
    label      text NOT NULL CHECK (btrim(label) <> ''),
    version    bigint NOT NULL DEFAULT 1,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    UNIQUE (tenant_id, code)
);

ALTER TABLE capability_domain ENABLE ROW LEVEL SECURITY;
ALTER TABLE capability_domain FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON capability_domain FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

ALTER TABLE capability ADD COLUMN action_patterns text[] NOT NULL DEFAULT '{}';

-- ── FORCE off for the data move only (0174's pattern) ───────────────────────────────────
ALTER TABLE capability        NO FORCE ROW LEVEL SECURITY;
ALTER TABLE portfolio         NO FORCE ROW LEVEL SECURITY;
ALTER TABLE capability_domain NO FORCE ROW LEVEL SECURITY;

-- ── The nine domains, for every tenant that already has capabilities ────────────────────
INSERT INTO capability_domain (tenant_id, code, label)
SELECT t.tenant_id, d.code, d.label
  FROM (SELECT DISTINCT tenant_id FROM capability) t
  CROSS JOIN (VALUES
      ('content',      'Content'),
      ('website',      'Website'),
      ('marketing',    'Marketing'),
      ('sales_crm',    'Sales & CRM'),
      ('fulfilment',   'Fulfilment'),
      ('conversation', 'Conversation'),
      ('research',     'Research'),
      ('money',        'Money'),
      ('operations',   'Operations')
  ) AS d(code, label)
ON CONFLICT (tenant_id, code) DO NOTHING;

-- Every existing capability starts in its tenant's `operations` domain.
UPDATE capability c
   SET domain_id = d.id
  FROM capability_domain d
 WHERE d.tenant_id = c.tenant_id
   AND d.code = 'operations'
   AND c.domain_id IS NULL;

ALTER TABLE capability ALTER COLUMN domain_id SET NOT NULL;
ALTER TABLE capability ADD CONSTRAINT capability_domain_fk
    FOREIGN KEY (domain_id) REFERENCES capability_domain (id);

-- ── The compatibility floor (0124/0174's pattern) ───────────────────────────────────────
-- The store resolves the domain explicitly. A raw writer (a fixture, a prior-release path)
-- that omits it would now fail the NOT NULL; this trigger ensures the nine rows and picks
-- `operations`, exactly as the portfolio trigger does for `portfolio_id`.
CREATE FUNCTION ensure_capability_default_domain() RETURNS trigger
LANGUAGE plpgsql
AS $$
BEGIN
    IF NEW.domain_id IS NULL THEN
        INSERT INTO capability_domain (tenant_id, code, label)
        VALUES
            (NEW.tenant_id, 'content', 'Content'),
            (NEW.tenant_id, 'website', 'Website'),
            (NEW.tenant_id, 'marketing', 'Marketing'),
            (NEW.tenant_id, 'sales_crm', 'Sales & CRM'),
            (NEW.tenant_id, 'fulfilment', 'Fulfilment'),
            (NEW.tenant_id, 'conversation', 'Conversation'),
            (NEW.tenant_id, 'research', 'Research'),
            (NEW.tenant_id, 'money', 'Money'),
            (NEW.tenant_id, 'operations', 'Operations')
        ON CONFLICT (tenant_id, code) DO NOTHING;

        SELECT id INTO NEW.domain_id
          FROM capability_domain
         WHERE tenant_id = NEW.tenant_id AND code = 'operations';
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER capability_default_domain
    BEFORE INSERT ON capability
    FOR EACH ROW EXECUTE FUNCTION ensure_capability_default_domain();

ALTER TABLE capability        FORCE ROW LEVEL SECURITY;
ALTER TABLE portfolio         FORCE ROW LEVEL SECURITY;
ALTER TABLE capability_domain FORCE ROW LEVEL SECURITY;

CREATE INDEX capability_tenant_domain_idx
    ON capability (tenant_id, domain_id);
