-- 0332_wbs_dependency.sql — conveyor#3835: typed WBS-to-WBS dependency edges.
--
-- Forward only: never edited after this slice closes (migrations/README.md).
--
-- The lineage model (ADR 0043, docs/plans/work-package-pr-lineage.md §2.4/§4 G5) records the
-- work-package graph as typed `needs` edges between WBS nodes; the A3 remediation plan carries
-- 3,155 such edges across 294 work packages. This table is the record-side home and
-- `wbs.dependencies_set` writes it; `snapshot --out` emits it as `msp.wbs_dependencies`
-- (`{id, from, to, kind, meta, created_at}`) so `work_package_lineage.py` resolves the same
-- graph. The edges are tenant-scoped, FORCE RLS; the store's cycle check runs in the writing
-- transaction and the self/duplicate checks are the database's second door.

CREATE TABLE wbs_dependency (
    id         uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id  uuid NOT NULL DEFAULT app_current_tenant(),
    from_node  uuid NOT NULL,
    to_node    uuid NOT NULL,
    kind       text NOT NULL CHECK (kind IN ('blocks', 'needs', 'supersedes', 'informs')),
    meta       jsonb NOT NULL DEFAULT '{}'::jsonb,
    created_at timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT wbs_dependency_tenant_fk FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT wbs_dependency_from_fk FOREIGN KEY (from_node) REFERENCES wbs_node (id) ON DELETE CASCADE,
    CONSTRAINT wbs_dependency_to_fk FOREIGN KEY (to_node) REFERENCES wbs_node (id) ON DELETE CASCADE,
    CONSTRAINT wbs_dependency_not_self CHECK (from_node <> to_node),
    CONSTRAINT wbs_dependency_edge_key UNIQUE (tenant_id, from_node, to_node, kind)
);
CREATE INDEX wbs_dependency_from_idx ON wbs_dependency (tenant_id, from_node);
CREATE INDEX wbs_dependency_to_idx ON wbs_dependency (tenant_id, to_node);

ALTER TABLE wbs_dependency ENABLE ROW LEVEL SECURITY;
ALTER TABLE wbs_dependency FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON wbs_dependency FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
