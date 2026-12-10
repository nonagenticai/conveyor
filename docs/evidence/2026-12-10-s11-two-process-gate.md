# S11 §7 two-process gate — executed 2026-12-10, one clause fails by design

The gate block in `docs/plans/slices/S11-procedures.md` §7 ran against the local stack
(BASE_URL `http://127.0.0.1:8937`, dev-a; serve/worker of this tree). The run itself completed:

- Run `01a261a4-51bb-7528-9f6d-20308c8448e9`: step 1 `cards.claim` succeeded, step 2 gated
  `cards.comment` succeeded, step 3 `cards.move` succeeded; run status `succeeded`; approval
  `01a261a4-53d3-7796-a7a3-11f0ca0cb8d0` decided by `dev:reviewer`, a dev-a admin distinct from
  the requester.
- Environment adaptations, valid but worth knowing: the catalogue's first project-type pair
  (`architecture`) refuses cards without an approved trace link; `development`'s card type
  declares acceptance, so done needs an approved `card_done` gate. `crm`/`crm_company`
  (empty acceptance) was used.

**The failing green-line clause.** The plan requires "three `run_step` rows are `succeeded` with
non-empty `input`/`output`". Position 2's stored input is `{}`. `crates/actions/src/process/step.rs:297-353`
routes any step carrying `gate_kind` through the gate branch; on approval it claims with input
`None` and records `Outcome::succeeded({"gate":"human_approval","decision":"approved"})` — it never
resolves the template or invokes `cards.comment`. The existing test
`an_approved_gate_records_the_step_once_without_invoking_an_action` (`process_step.rs:727`) asserts
this deliberately.

**The contradiction, for the owner.** S11 §5.5 and §7's own comment say the approved gate enqueues
the step and resumes it ("parks for approval, then runs once"); the executor and its test say the
gate is the step and its action is not invoked. Under the executor, no three-step shape with a gate
can give every `run_step` a non-empty input, so SEED.11's executed gate cannot reach the plan's
green line until the behaviour is decided.

**Status.** SEED.11 stays open with this receipt as the executed evidence and the clause named; the
`--procedure-defaults` check correctly refuses. No exit-0 receipt line was added to the plan.
