# Rollback drill receipt — #2115 REL.8 (fixture, complete)

Revision: 4a429c6c51d0e9b7a3f2c8d1e0b6a5f4c3d2e1b0
Scope: a disposable tenant carrying a destructive migration card

Duration: 9m 12s

## Applier

Applier: the deployment repository (gitops-production) through Flux GitOps — the pin and its
revert were committed there and reconciled; conveyor's own applier was not used.

## Destructive migration boundary

Destructive migration: `0091_drop_scratch_events.sql` applied live on the disposable tenant.
Refusal test: `cargo test -p conveyor-store --test destructive_guard` refuses the same card
(exit 0; the refusal is asserted, not assumed).

## Budget binding

Budget binding: a tenant-default binding, with a programme override and a job override; the
tenant default (10 000 credits) and the per-binding defaults are recorded. ADR 0029 is the
decision this line binds to.
