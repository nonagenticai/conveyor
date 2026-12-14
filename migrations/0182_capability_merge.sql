-- 0182_capability_merge.sql — one capability definition, one id space (#2377 P2; D12 ruling 2).
--
-- Expand-only. `capability` gains the business identity it lacked: a portfolio, a parent and a
-- domain. Every `business_capability` row is copied in with its id preserved, so a later release
-- can point a read at one table; the business table is retained unchanged for one release as the
-- prior release's rollback path (the new store reads and writes only `capability`) and is dropped
-- by a contract migration once the prior release no longer runs. The four
-- `business_capabilities.*` actions retire in this release's code, not by a schema change.
--
-- ⚠️ The code stays TENANT-unique for this release. The prior release's seed import targets
-- `ON CONFLICT (tenant_id, code)`; dropping that constraint here would make an application-only
-- rollback fail (`42P10`). Portfolio-scoped codes are the contract migration's change, after the
-- prior release no longer runs. A business row whose code collides with an existing capability is
-- renamed deterministically and its original code is kept in `meta.merged_code`.

-- ── 0. FORCE off for the data move only (0020's measured rule) ──────────────────────────
-- Both tables are FORCE-RLS. A migration that runs as the table owner (not a superuser) sees
-- zero rows under FORCE, so the backfill and the copy would be silent no-ops. The migration is
-- transactional, so a failure restores FORCE.
ALTER TABLE capability          NO FORCE ROW LEVEL SECURITY;
ALTER TABLE business_capability NO FORCE ROW LEVEL SECURITY;
ALTER TABLE portfolio           NO FORCE ROW LEVEL SECURITY;

-- ── 1. The default portfolio for every tenant that already has capabilities ──────────────
INSERT INTO portfolio (tenant_id, key, name)
SELECT DISTINCT tenant_id, 'default', 'Default portfolio'
  FROM capability
ON CONFLICT (tenant_id, key) DO NOTHING;

-- ── 2. The business identity columns ────────────────────────────────────────────────────
ALTER TABLE capability ADD COLUMN portfolio_id uuid;
ALTER TABLE capability ADD COLUMN parent_id    uuid;
ALTER TABLE capability ADD COLUMN domain_id    uuid;

UPDATE capability c
   SET portfolio_id = p.id
  FROM portfolio p
 WHERE p.tenant_id = c.tenant_id
   AND p.key = 'default'
   AND c.portfolio_id IS NULL;

ALTER TABLE capability ALTER COLUMN portfolio_id SET NOT NULL;
ALTER TABLE capability ADD CONSTRAINT capability_portfolio_fk
    FOREIGN KEY (portfolio_id) REFERENCES portfolio (id);

-- ── 3. Copy the business capabilities, ids preserved ────────────────────────────────────
-- A code that already exists in the tenant (the 20 seed rows) is renamed deterministically and
-- the original is kept in meta: a silent overwrite would lose a tenant's vocabulary.
INSERT INTO capability
    (id, tenant_id, portfolio_id, code, label, description, status, meta, version,
     created_at, updated_at)
SELECT bc.id,
       bc.tenant_id,
       bc.portfolio_id,
       CASE
           WHEN EXISTS (
               SELECT 1 FROM capability c
                WHERE c.tenant_id = bc.tenant_id
                  AND c.code = bc.key)
           THEN bc.key || '_' || substr(bc.id::text, 1, 8)
           ELSE bc.key
       END,
       bc.name,
       bc.description,
       bc.status,
       CASE
           WHEN EXISTS (
               SELECT 1 FROM capability c
                WHERE c.tenant_id = bc.tenant_id
                  AND c.code = bc.key)
           THEN bc.meta || jsonb_build_object('merged_code', bc.key)
           ELSE bc.meta
       END,
       bc.version,
       bc.created_at,
       bc.updated_at
  FROM business_capability bc
ON CONFLICT (id) DO NOTHING;

-- Parents in a second pass: the self-FK must see the whole copied set first.
UPDATE capability c
   SET parent_id = bc.parent_id
  FROM business_capability bc
 WHERE c.id = bc.id
   AND bc.parent_id IS NOT NULL;
ALTER TABLE capability ADD CONSTRAINT capability_parent_fk
    FOREIGN KEY (parent_id) REFERENCES capability (id);

-- ── 4. The compatibility floor (0124's pattern) ─────────────────────────────────────────
-- The store resolves the portfolio explicitly; this trigger keeps a raw writer that omits it
-- from failing the new NOT NULL, and it creates the same `default` portfolio 0124 uses.
CREATE FUNCTION ensure_capability_default_portfolio() RETURNS trigger
LANGUAGE plpgsql
AS $$
BEGIN
    IF NEW.portfolio_id IS NULL THEN
        INSERT INTO portfolio (tenant_id, key, name)
        VALUES (NEW.tenant_id, 'default', 'Default portfolio')
        ON CONFLICT (tenant_id, key) DO NOTHING;

        SELECT id INTO NEW.portfolio_id
          FROM portfolio
         WHERE tenant_id = NEW.tenant_id AND key = 'default';
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER capability_default_portfolio
    BEFORE INSERT ON capability
    FOR EACH ROW EXECUTE FUNCTION ensure_capability_default_portfolio();

-- ── 5. Indexes and the readable schema comment ──────────────────────────────────────────
ALTER TABLE capability          FORCE ROW LEVEL SECURITY;
ALTER TABLE business_capability FORCE ROW LEVEL SECURITY;
ALTER TABLE portfolio           FORCE ROW LEVEL SECURITY;

CREATE INDEX capability_portfolio_idx
    ON capability (tenant_id, portfolio_id, status, updated_at DESC, id);
CREATE INDEX capability_parent_idx
    ON capability (tenant_id, parent_id) WHERE parent_id IS NOT NULL;

COMMENT ON TABLE capability IS
    'One capability definition (#2377, D12): business meaning (portfolio, parent, domain), action '
    'coverage, the configured agent executor and its autonomy. It replaces business_capability; '
    'that table is retained unchanged for one release as the prior release''s rollback path.';
