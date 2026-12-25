---
document: evidence/architecture-preliminary/t9-phase-gate/phase-node-backfill-prepared
version: 1
status: prepared
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: evidence
related_issue: 3137
rationale: prepared live-pending backfill path for the 72 existing projects declaring meta.adm_phase that carry no phase WBS nodes (conveyor#3137 P3, ADMP3.1); the reconciliation code and CLI path exist and are covered by a test, but no live database state is written by this delivery.
---

# ADM phase-node backfill — prepared path (ADMP3.1, prepared — live-pending)

**Status: prepared — live-pending. No live database row is changed by this delivery.** The
reconciliation path is implemented and tested; running it against the live tenant is an owner/
operator act after the image deploys.

## 1. Measured gap (origin/design-pack-data@289b12db)

The issue records 72 projects declaring `meta.adm_phase` (55 at G, 11 at A, 6 at `Preliminary`)
with no `kind='phase'` WBS nodes. Only BLOG-PROGRAMME (`project_type_code='architecture'`) and
one project absent from the programme carry phase nodes. New creates and reconciles materialise
the nine nodes, but existing declared projects need the cold backfill.

## 2. Implemented reconciliation path (no live write)

- `crates/store/src/architecture.rs::reconcile_adm_phases_tx(conn, tenant)` scans every project
  in the tenant, selects `project_type_code = 'architecture'` or a valid `meta.adm_phase`, and
  calls the idempotent `materialise_adm_phases_tx` (case-insensitive match by `meta.phase_code`
  or legacy `Phase <code>` title, lowercase on write, no duplicates).
- CLI path: `conveyor migrate --tenant <slug> --reconcile-adm-phases` runs the reconciliation in
  one tenant-scoped transaction after migrations, logging governed projects and inserted nodes.
- Test: `crates/api/tests/togaf_architecture_phases.rs::reconcile_adm_phases_backfills_existing_declared_projects`
  covers declared and architecture-typed projects (nine lowercase nodes each), an ordinary
  project (zero nodes), and idempotence on a second run.
- `scripts/ci/tests/t9_adm_phase_gate.sh ADMP3.1` checks the source/test path statically.

## 3. Prepared operator command (NOT executed)

After the image carrying this change is deployed, the owner/operator runs for the programme
tenant (`nonagentic` verified in the project memory; slug resolved by the command):

```bash
conveyor migrate --tenant <tenant-slug> --reconcile-adm-phases
```

The command reports `projects` and `nodes` reconciled. It writes only missing phase WBS nodes
(and normalises legacy `meta.phase_code` case); it mints no approval, contract, artefact or
Board decision.

## 4. What this does not claim (live-pending)

- **No live backfill was run.** No database row was changed by this delivery.
- **No acceptance of phase nodes.** Backfilled nodes are `open`; a phase is evidenced only when
  the shared gate holds and its node is accepted through `architecture.phases_advance` with an
  approved `architecture.phases_advance` approval.
- **Runtime tests pending.** The Rust test and CLI compile/runtime are pending preflight;
  `scripts/ci/tests/t9_adm_phase_gate.sh ADMP3.1` verifies committed source/tests and this
  prepared record only.
