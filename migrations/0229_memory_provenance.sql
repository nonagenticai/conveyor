-- 0229_memory_provenance.sql — MEM-7: idempotent `memory.remember` by caller `client_key`.
--
-- A caller may supply an optional `client_key`. A retried call with the same key in the same
-- tenant returns the existing row instead of inserting a duplicate; the partial unique index
-- expresses exactly that and leaves the many keyless rows unconstrained. A blank key is
-- refused at the table as well as by the action.
--
-- Expand only: one nullable column plus one partial unique index; the prior release keeps
-- reading and writing rows unchanged.

ALTER TABLE work_package_memory ADD COLUMN client_key text;

ALTER TABLE work_package_memory
    ADD CONSTRAINT work_package_memory_client_key_not_blank
    CHECK (client_key IS NULL OR btrim(client_key) <> '');

CREATE UNIQUE INDEX uq_work_package_memory_client_key
    ON work_package_memory (tenant_id, client_key)
    WHERE client_key IS NOT NULL;
