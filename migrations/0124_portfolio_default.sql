-- 0124_portfolio_default.sql — the default portfolio for writers that do not name one
-- (renumbered above #1169's 0122 collaboration migration at this merge).
--
-- 0123 made programme.portfolio_id and project.portfolio_id NOT NULL, but the prior release and
-- several raw fixtures insert without them. Every migration must be expand/contract (migrate.rs):
-- a prior-release writer has to keep working against the newer schema. The default portfolio
-- 0123 backfilled is the placement for such a write.
--
-- A column DEFAULT cannot do this: it cannot read the row's tenant_id and it cannot create the
-- portfolio when the tenant has none. A BEFORE INSERT trigger can, and it keeps the NOT NULL
-- guarantee (constraints run after BEFORE triggers). The store still resolves the portfolio
-- explicitly on every application path; this is the compatibility floor, not the model.

-- Two functions, not one with a TG_TABLE_NAME branch: PL/pgSQL resolves a record field when
-- the statement executes, and `NEW.programme_id` does not exist on `programme`. Referencing it
-- in the programme trigger's function made every programme insert fail with 42703 (caught by
-- the store tests before the PR).
CREATE FUNCTION ensure_programme_default_portfolio() RETURNS trigger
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

CREATE FUNCTION ensure_project_default_portfolio() RETURNS trigger
LANGUAGE plpgsql
AS $$
BEGIN
    IF NEW.portfolio_id IS NULL THEN
        -- A project placed under a programme follows that programme's portfolio.
        IF NEW.programme_id IS NOT NULL THEN
            SELECT portfolio_id INTO NEW.portfolio_id
              FROM programme
             WHERE tenant_id = NEW.tenant_id AND id = NEW.programme_id;
        END IF;

        IF NEW.portfolio_id IS NULL THEN
            INSERT INTO portfolio (tenant_id, key, name)
            VALUES (NEW.tenant_id, 'default', 'Default portfolio')
            ON CONFLICT (tenant_id, key) DO NOTHING;

            SELECT id INTO NEW.portfolio_id
              FROM portfolio
             WHERE tenant_id = NEW.tenant_id AND key = 'default';
        END IF;
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER programme_default_portfolio
    BEFORE INSERT ON programme
    FOR EACH ROW EXECUTE FUNCTION ensure_programme_default_portfolio();

CREATE TRIGGER project_default_portfolio
    BEFORE INSERT ON project
    FOR EACH ROW EXECUTE FUNCTION ensure_project_default_portfolio();
