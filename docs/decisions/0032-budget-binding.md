# 0032 — The budget binding is tenant-default, with programme and job overrides

Status: Accepted · Date: 2026-12-10 · Owner decision: 2026-12-10 — "the budget binding is a
tenant-default binding with programme and job overrides, with the tenant default and per-binding
defaults recorded" · Issue: #2115 (REL.8) · Related: the deferred spend target (owner,
2026-11-26: no spend target until the conveyor is whole)

## Context

A budget is a limit on spend. Before this decision the binding scope was undecided: a limit could
have belonged to a tenant, a programme or a job, and nothing recorded which scope applies when
several are present, or what limit applies when a binding exists without its own value.

P4.2 of package C (#2115) requires the boundary to be decided and recorded, and REL.8's gate
(`scripts/ci/tests/rollback_drill.sh`) reads this record. This ADR records the decision only.
Package C's out-of-scope forbids a schema change, so this unit adds no migration and no binding
table; the decision is implemented where budgets land.

## Decision

1. **The binding scope is the tenant by default.** A budget binding with no narrower override is
   a tenant-default binding: it bounds all spend under that tenant.
2. **A programme binding overrides the tenant default for that programme's work; a job binding
   overrides it for that job.** Resolution order, most specific first: job, then programme, then
   tenant. A job under a programme uses the job's binding when one exists, the programme's when
   it does not, and the tenant default otherwise.
3. **Defaults are recorded, not implied.** The tenant default limit is recorded on the tenant
   binding, and every programme and job binding carries its own recorded default. An override
   with no recorded default refuses rather than falling back silently.

## Consequences

- A receipt for the rollback drill (REL.8) names the binding scope and its defaults; the gate
  refuses a receipt that leaves either unrecorded.
- No schema is added by package C. This record is the decision the later implementation must
  satisfy; any migration is a separate unit with its own issue.
