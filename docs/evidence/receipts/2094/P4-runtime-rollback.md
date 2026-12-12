# P4 receipt — the runtime, deploy and rollback proofs

Unit: conveyor#2094 · measured 2026-12-10 at deployed `a2c2b72af4`. A proof that cannot run is
recorded with its refusal and the exact command; a decision the session cannot make is recorded
as such.

## P4.1 — the runtime proofs

<!-- runtime: router-rehearsal -->
### live-router rehearsal

- Status: GATED
- Prerequisite: a router token and a real provider response on a tenant with a sealed licence
  (the owner-approved chain, #2084).
- Command: the rehearsal's recorded invocation with the router token, capturing the provider
  response.
- Missing: no sealed token in this session.

<!-- runtime: ops-live-proof -->
### `scripts/ops-live-proof.sh` — the live clause

- Status: GATED
- Prerequisite: a deployment carrying `ca155fada` and `conveyor-ctl`. **The deployed revision
  `a2c2b72af4` does not contain `ca155fada`** (`git merge-base --is-ancestor ca155fada
  a2c2b72af4` exits non-zero), and `conveyor-ctl` is absent from this host; the harness env gate
  still skips `the_live_read_returns_the_pod_list`.
- Command: `bash scripts/ops-live-proof.sh` after a deploy carrying `ca155fada`; the pod-list
  read is `the_live_read_returns_the_pod_list` and must run, not be skipped.
- Refusal recorded: the deployed build cannot satisfy the clause; a deploy is required first.

<!-- runtime: t12-p7 -->
### T12 P7's live half

- Status: GATED
- Prerequisite: the tranche-12 live tenant and the T12 programme chain.
- Command: T12 P7's recorded live invocation; its owner is the T12 lane (#2018).

<!-- runtime: benefit-delta -->
### a live benefit delta

- Status: GATED
- Prerequisite: a live tenant run. `architecture_and_benefits_acceptance` alone is a harness
  test, not a live measurement.
- Command: the benefit measurement against the live tenant, recorded with the delta.

<!-- runtime: t11-threshold -->
### the T11 live tenant threshold row

- Status: GATED
- Prerequisite: the live tenant the T11 review could not see.
- Command: read the tenant's threshold row back and record it; the T11 review's live gap closes
  with that read.

## P4.2 — the deploy, migration and budget boundaries

<!-- p42: applier -->
### the production deploy applier gap

- Status: GATED
- Prerequisite: an ops window. The rollback must run through the **deployment repository and
  GitOps**, not conveyor's applier; the applier is the dev path and must not be the production
  rollback path.
- Command: the rollback exercise through the deployment repository and GitOps, timed end to end;
  the bound is ≤15 min, measured to `/health` at the restored digest.

<!-- p42: destructive-migration -->
### the destructive migration boundary

- Status: GATED
- Prerequisite: a disposable tenant with a destructive migration card. The refusal test exists;
  the live run beside it is owed.
- Command: apply the destructive migration card on the disposable tenant, with the refusal case
  (no approved gate) exercised first and the approved case second.

<!-- p42: budget-binding -->
### the budget binding

- Status: DECISION-REQUIRED
- Prerequisite: the programme owner's decision. The scope is one of tenant, programme or job,
  with tenant and per-binding defaults recorded. Proposed default: tenant scope, overridable per
  binding; the owner decides and the decision is recorded with its scope and defaults.
- Command: the spend-budget binding is read back after the decision; no spend target is set
  until the conveyor is whole (owner 2026-11-26), so the binding is recorded, not enforced.
