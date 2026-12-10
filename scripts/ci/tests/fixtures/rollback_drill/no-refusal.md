# Rollback drill receipt — #2115 REL.8 (fixture, no refusal test)

Revision: 4a429c6c51d0e9b7a3f2c8d1e0b6a5f4c3d2e1b0
Scope: a disposable tenant carrying a destructive migration card

Duration: 9m 12s

## Applier

Applier: the deployment repository (gitops-production) through Flux GitOps — conveyor's own
applier was not used.

## Destructive migration boundary

Destructive migration: `0091_drop_scratch_events.sql` applied live on the disposable tenant.

## Budget binding

Budget binding: a tenant-default binding, with a programme override and a job override; the
tenant default and the per-binding defaults are recorded. ADR 0029.
